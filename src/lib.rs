//! # qnx-safe
//!
//! Safe Rust wrappers for QNX OS 8.0 message passing: channels, connections,
//! `MsgSend` / `MsgReceive` / `MsgReply` and pulses.
//!
//! The goal is to remove the usual ways message passing goes wrong:
//!
//! * a server that forgets to reply leaves its client blocked forever, so
//!   [`Request`] replies with an error if it is dropped unanswered;
//! * channel and connection ids leak or get reused after close, so
//!   [`Channel`] and [`Connection`] clean up on `Drop`;
//! * raw pointer + length pairs are replaced by slices.
//!
//! All kernel calls go through the [`Backend`] trait. On QNX the real
//! [`qnx::QnxBackend`] is used; on any other host a [`mock::MockBackend`] with
//! the same blocking semantics lets you develop and test without a target.

pub mod backend;
pub mod error;
pub mod mock;
#[cfg(target_os = "nto")]
pub mod qnx;

pub use backend::{Backend, Received};
pub use error::{Error, Result};

use std::sync::Arc;

/// The backend used by default: real QNX calls on QNX, the mock elsewhere.
#[cfg(target_os = "nto")]
pub type DefaultBackend = qnx::QnxBackend;
#[cfg(not(target_os = "nto"))]
pub type DefaultBackend = mock::MockBackend;

/// A pulse: a small asynchronous notification (does not block the sender).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pulse {
    pub code: i8,
    pub value: i32,
}

/// What a server gets from [`Channel::receive`].
pub enum Event<'a, B: Backend> {
    Request(Request<'a, B>),
    Pulse(Pulse),
}

/// A message waiting for a reply. **Must be answered.** If it is dropped
/// without calling [`Request::reply`], the client is released with an
/// `EIO` error instead of staying blocked forever.
pub struct Request<'a, B: Backend> {
    be: Arc<B>,
    rcvid: i32,
    data: &'a [u8],
    answered: bool,
}

impl<'a, B: Backend> Request<'a, B> {
    /// The bytes the client sent.
    pub fn data(&self) -> &[u8] {
        self.data
    }

    /// Answer the client. `status` is what its `send` returns.
    pub fn reply(mut self, status: i64, data: &[u8]) -> Result<()> {
        self.answered = true;
        self.be.msg_reply(self.rcvid, status, data)
    }

    /// Release the client with an error status (a negative errno by convention).
    pub fn fail(self, errno: i32) -> Result<()> {
        self.reply(-i64::from(errno), &[])
    }
}

impl<B: Backend> Drop for Request<'_, B> {
    fn drop(&mut self) {
        if !self.answered {
            let _ = self
                .be
                .msg_reply(self.rcvid, -i64::from(error::errno::EIO), &[]);
        }
    }
}

/// A receiving endpoint. Destroyed when dropped.
pub struct Channel<B: Backend = DefaultBackend> {
    be: Arc<B>,
    chid: i32,
}

impl<B: Backend> Channel<B> {
    pub fn create(be: &Arc<B>) -> Result<Self> {
        let chid = be.channel_create()?;
        Ok(Self {
            be: Arc::clone(be),
            chid,
        })
    }

    /// Open a client connection to this channel.
    pub fn connect(&self) -> Result<Connection<B>> {
        let coid = self.be.connect_attach(self.chid)?;
        Ok(Connection {
            be: Arc::clone(&self.be),
            coid,
        })
    }

    /// Block until a message or pulse arrives. `buf` receives message bytes.
    pub fn receive<'a>(&self, buf: &'a mut [u8]) -> Result<Event<'a, B>> {
        match self.be.msg_receive(self.chid, buf)? {
            Received::Pulse { code, value } => Ok(Event::Pulse(Pulse { code, value })),
            Received::Message { rcvid, len } => Ok(Event::Request(Request {
                be: Arc::clone(&self.be),
                rcvid,
                data: &buf[..len],
                answered: false,
            })),
        }
    }
}

impl<B: Backend> Drop for Channel<B> {
    fn drop(&mut self) {
        let _ = self.be.channel_destroy(self.chid);
    }
}

/// A client's handle to a channel. Detached when dropped.
pub struct Connection<B: Backend = DefaultBackend> {
    be: Arc<B>,
    coid: i32,
}

impl<B: Backend> Connection<B> {
    /// Send `msg` and block until the server replies. The reply bytes are
    /// copied into `reply`; the return value is the server's status.
    pub fn send(&self, msg: &[u8], reply: &mut [u8]) -> Result<i64> {
        self.be.msg_send(self.coid, msg, reply)
    }

    /// Send a pulse. Never blocks.
    pub fn send_pulse(&self, priority: i32, code: i8, value: i32) -> Result<()> {
        self.be.pulse_send(self.coid, priority, code, value)
    }
}

impl<B: Backend> Drop for Connection<B> {
    fn drop(&mut self) {
        let _ = self.be.connect_detach(self.coid);
    }
}
