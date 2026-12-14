use crate::error::Result;

/// What `msg_receive` produced.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Received {
    /// A message from a client. `rcvid` must be answered with `msg_reply`.
    /// `len` bytes were written into the caller's buffer.
    Message { rcvid: i32, len: usize },
    /// A pulse: a small, non-blocking notification.
    Pulse { code: i8, value: i32 },
}

/// The raw kernel operations the safe layer is built on.
///
/// Two implementations exist: [`crate::qnx::QnxBackend`] (real QNX Neutrino
/// calls, only compiled for `target_os = "nto"`) and [`crate::mock::MockBackend`]
/// (pure Rust, runs on any host, used for tests and development).
pub trait Backend: Send + Sync + 'static {
    fn channel_create(&self) -> Result<i32>;
    fn channel_destroy(&self, chid: i32) -> Result<()>;
    /// Attach to a channel in this process / node. Returns a connection id.
    fn connect_attach(&self, chid: i32) -> Result<i32>;
    fn connect_detach(&self, coid: i32) -> Result<()>;
    /// Blocking send. Returns the `status` the server passed to `msg_reply`.
    /// The server's reply bytes are copied into `reply` (up to its length).
    fn msg_send(&self, coid: i32, send: &[u8], reply: &mut [u8]) -> Result<i64>;
    /// Blocking receive on a channel.
    fn msg_receive(&self, chid: i32, buf: &mut [u8]) -> Result<Received>;
    fn msg_reply(&self, rcvid: i32, status: i64, reply: &[u8]) -> Result<()>;
    fn pulse_send(&self, coid: i32, priority: i32, code: i8, value: i32) -> Result<()>;
}
