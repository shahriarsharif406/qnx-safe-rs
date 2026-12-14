//! A pure-Rust implementation of [`Backend`] with the same blocking semantics
//! as QNX message passing: `msg_send` blocks until the server replies.

use crate::backend::{Backend, Received};
use crate::error::{errno, Error, Result};
use std::collections::{HashMap, VecDeque};
use std::sync::mpsc::{self, Sender};
use std::sync::{Condvar, Mutex};

enum Item {
    Msg { rcvid: i32, data: Vec<u8> },
    Pulse { code: i8, value: i32 },
}

#[derive(Default)]
struct Chan {
    queue: VecDeque<Item>,
}

#[derive(Default)]
struct State {
    next_id: i32,
    chans: HashMap<i32, Chan>,
    conns: HashMap<i32, i32>,
    pending: HashMap<i32, Sender<(i64, Vec<u8>)>>,
}

/// Host-side stand-in for the QNX kernel IPC.
#[derive(Default)]
pub struct MockBackend {
    state: Mutex<State>,
    cv: Condvar,
}

impl MockBackend {
    pub fn new() -> Self {
        Self::default()
    }

    fn next(state: &mut State) -> i32 {
        state.next_id += 1;
        state.next_id
    }
}

impl Backend for MockBackend {
    fn channel_create(&self) -> Result<i32> {
        let mut s = self.state.lock().unwrap();
        let id = Self::next(&mut s);
        s.chans.insert(id, Chan::default());
        Ok(id)
    }

    fn channel_destroy(&self, chid: i32) -> Result<()> {
        let mut s = self.state.lock().unwrap();
        let chan = s.chans.remove(&chid).ok_or(Error::Os(errno::EBADF))?;
        // Clients still waiting for a reply get an error instead of hanging.
        for item in chan.queue {
            if let Item::Msg { rcvid, .. } = item {
                s.pending.remove(&rcvid);
            }
        }
        s.conns.retain(|_, c| *c != chid);
        drop(s);
        self.cv.notify_all();
        Ok(())
    }

    fn connect_attach(&self, chid: i32) -> Result<i32> {
        let mut s = self.state.lock().unwrap();
        if !s.chans.contains_key(&chid) {
            return Err(Error::Os(errno::EBADF));
        }
        let id = Self::next(&mut s);
        s.conns.insert(id, chid);
        Ok(id)
    }

    fn connect_detach(&self, coid: i32) -> Result<()> {
        let mut s = self.state.lock().unwrap();
        s.conns
            .remove(&coid)
            .map(|_| ())
            .ok_or(Error::Os(errno::EBADF))
    }

    fn msg_send(&self, coid: i32, send: &[u8], reply: &mut [u8]) -> Result<i64> {
        let rx = {
            let mut s = self.state.lock().unwrap();
            let chid = *s.conns.get(&coid).ok_or(Error::Os(errno::EBADF))?;
            if !s.chans.contains_key(&chid) {
                return Err(Error::Os(errno::EBADF));
            }
            let rcvid = Self::next(&mut s);
            let (tx, rx) = mpsc::channel();
            s.pending.insert(rcvid, tx);
            s.chans.get_mut(&chid).unwrap().queue.push_back(Item::Msg {
                rcvid,
                data: send.to_vec(),
            });
            rx
        };
        self.cv.notify_all();
        match rx.recv() {
            Ok((status, data)) => {
                let n = data.len().min(reply.len());
                reply[..n].copy_from_slice(&data[..n]);
                Ok(status)
            }
            Err(_) => Err(Error::Os(errno::EBADF)),
        }
    }

    fn msg_receive(&self, chid: i32, buf: &mut [u8]) -> Result<Received> {
        let mut s = self.state.lock().unwrap();
        loop {
            let chan = s.chans.get_mut(&chid).ok_or(Error::Closed)?;
            if let Some(item) = chan.queue.pop_front() {
                return match item {
                    Item::Pulse { code, value } => Ok(Received::Pulse { code, value }),
                    Item::Msg { rcvid, data } => {
                        if data.len() > buf.len() {
                            if let Some(tx) = s.pending.remove(&rcvid) {
                                let _ = tx.send((-(errno::EMSGSIZE as i64), Vec::new()));
                            }
                            Err(Error::BufferTooSmall {
                                needed: data.len(),
                                available: buf.len(),
                            })
                        } else {
                            buf[..data.len()].copy_from_slice(&data);
                            Ok(Received::Message {
                                rcvid,
                                len: data.len(),
                            })
                        }
                    }
                };
            }
            s = self.cv.wait(s).unwrap();
        }
    }

    fn msg_reply(&self, rcvid: i32, status: i64, reply: &[u8]) -> Result<()> {
        let tx = self
            .state
            .lock()
            .unwrap()
            .pending
            .remove(&rcvid)
            .ok_or(Error::Os(errno::EINVAL))?;
        tx.send((status, reply.to_vec()))
            .map_err(|_| Error::Os(errno::EBADF))
    }

    fn pulse_send(&self, coid: i32, _priority: i32, code: i8, value: i32) -> Result<()> {
        {
            let mut s = self.state.lock().unwrap();
            let chid = *s.conns.get(&coid).ok_or(Error::Os(errno::EBADF))?;
            s.chans
                .get_mut(&chid)
                .ok_or(Error::Os(errno::EBADF))?
                .queue
                .push_back(Item::Pulse { code, value });
        }
        self.cv.notify_all();
        Ok(())
    }
}
