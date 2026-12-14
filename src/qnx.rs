//! Real QNX Neutrino backend. Only compiled for `target_os = "nto"`.
//!
//! STATUS: written against `<sys/neutrino.h>` from QNX SDP 8.0 documentation.
//! It has NOT yet been compiled or run on a QNX target by the author; see the
//! README for the verification checklist.

use crate::backend::{Backend, Received};
use crate::error::{Error, Result};
use std::os::raw::{c_int, c_long, c_uint, c_void};

// `_NTO_SIDE_CHANNEL`: marks a connection id as belonging to a channel
// (not a file descriptor).
const NTO_SIDE_CHANNEL: c_uint = 0x4000_0000;

extern "C" {
    fn ChannelCreate(flags: c_uint) -> c_int;
    fn ChannelDestroy(chid: c_int) -> c_int;
    fn ConnectAttach(nd: u32, pid: i32, chid: c_int, index: c_uint, flags: c_int) -> c_int;
    fn ConnectDetach(coid: c_int) -> c_int;
    fn MsgSend(
        coid: c_int,
        smsg: *const c_void,
        sbytes: c_int,
        rmsg: *mut c_void,
        rbytes: c_int,
    ) -> c_long;
    fn MsgReceive(chid: c_int, msg: *mut c_void, bytes: c_int, info: *mut c_void) -> c_int;
    fn MsgReply(rcvid: c_int, status: c_long, msg: *const c_void, size: c_int) -> c_int;
    fn MsgSendPulse(coid: c_int, priority: c_int, code: c_int, value: c_int) -> c_int;
}

fn last_errno() -> Error {
    Error::Os(std::io::Error::last_os_error().raw_os_error().unwrap_or(0))
}

/// Size of `struct _pulse` on 64-bit targets: type(2) subtype(2) code(1)
/// reserved(3) value(8) scoid(4) + padding.
const PULSE_BYTES: usize = 24;

/// Calls straight into the QNX kernel.
#[derive(Default, Clone, Copy)]
pub struct QnxBackend;

impl QnxBackend {
    pub fn new() -> Self {
        QnxBackend
    }
}

impl Backend for QnxBackend {
    fn channel_create(&self) -> Result<i32> {
        // SAFETY: plain syscall wrapper with no pointer arguments.
        let r = unsafe { ChannelCreate(0) };
        if r == -1 {
            Err(last_errno())
        } else {
            Ok(r)
        }
    }

    fn channel_destroy(&self, chid: i32) -> Result<()> {
        // SAFETY: plain syscall wrapper with no pointer arguments.
        let r = unsafe { ChannelDestroy(chid) };
        if r == -1 {
            Err(last_errno())
        } else {
            Ok(())
        }
    }

    fn connect_attach(&self, chid: i32) -> Result<i32> {
        // nd = 0 (local node), pid = 0 (this process).
        // SAFETY: plain syscall wrapper with no pointer arguments.
        let r = unsafe { ConnectAttach(0, 0, chid, NTO_SIDE_CHANNEL, 0) };
        if r == -1 {
            Err(last_errno())
        } else {
            Ok(r)
        }
    }

    fn connect_detach(&self, coid: i32) -> Result<()> {
        // SAFETY: plain syscall wrapper with no pointer arguments.
        let r = unsafe { ConnectDetach(coid) };
        if r == -1 {
            Err(last_errno())
        } else {
            Ok(())
        }
    }

    fn msg_send(&self, coid: i32, send: &[u8], reply: &mut [u8]) -> Result<i64> {
        let sl =
            c_int::try_from(send.len()).map_err(|_| Error::Os(crate::error::errno::EMSGSIZE))?;
        let rl =
            c_int::try_from(reply.len()).map_err(|_| Error::Os(crate::error::errno::EMSGSIZE))?;
        // SAFETY: both pointers come from live slices and the lengths passed
        // are exactly those slices' lengths; the kernel reads/writes no more.
        let r = unsafe {
            MsgSend(
                coid,
                send.as_ptr().cast(),
                sl,
                reply.as_mut_ptr().cast(),
                rl,
            )
        };
        if r == -1 {
            Err(last_errno())
        } else {
            Ok(r as i64)
        }
    }

    fn msg_receive(&self, chid: i32, buf: &mut [u8]) -> Result<Received> {
        // A pulse is delivered into `buf`, so it must be able to hold one.
        if buf.len() < PULSE_BYTES {
            return Err(Error::BufferTooSmall {
                needed: PULSE_BYTES,
                available: buf.len(),
            });
        }
        let bl = c_int::try_from(buf.len()).unwrap_or(c_int::MAX);
        // `struct _msg_info` is filled by the kernel; we only read `msglen`.
        // 64 zeroed, 8-aligned bytes is larger than the real struct.
        let mut info = [0u64; 8];
        // SAFETY: `buf` is a live mutable slice of `bl` bytes; `info` is a
        // live buffer at least as large as `struct _msg_info`.
        let r = unsafe { MsgReceive(chid, buf.as_mut_ptr().cast(), bl, info.as_mut_ptr().cast()) };
        match r {
            -1 => Err(last_errno()),
            0 => {
                // struct _pulse: code at byte 4, value (sigval) at byte 8.
                let code = buf[4] as i8;
                let value = i32::from_ne_bytes([buf[8], buf[9], buf[10], buf[11]]);
                Ok(Received::Pulse { code, value })
            }
            rcvid => {
                // `struct _msg_info64` (<sys/neutrino.h>, verified on QNX 8.0):
                // nd(0) srcnd(4) pid(8) tid(12) chid(16) scoid(20) coid(24)
                // priority:i16(28) flags:i16(30) msglen:i64(32) ...
                let bytes: &[u8; 64] = unsafe { &*(info.as_ptr().cast::<[u8; 64]>()) };
                let msglen = i64::from_ne_bytes([
                    bytes[32], bytes[33], bytes[34], bytes[35], bytes[36], bytes[37], bytes[38],
                    bytes[39],
                ]);
                let len = usize::try_from(msglen).unwrap_or(0).min(buf.len());
                Ok(Received::Message { rcvid, len })
            }
        }
    }

    fn msg_reply(&self, rcvid: i32, status: i64, reply: &[u8]) -> Result<()> {
        let n =
            c_int::try_from(reply.len()).map_err(|_| Error::Os(crate::error::errno::EMSGSIZE))?;
        // SAFETY: `reply` is a live slice of exactly `n` bytes.
        let r = unsafe { MsgReply(rcvid, status as c_long, reply.as_ptr().cast(), n) };
        if r == -1 {
            Err(last_errno())
        } else {
            Ok(())
        }
    }

    fn pulse_send(&self, coid: i32, priority: i32, code: i8, value: i32) -> Result<()> {
        // SAFETY: plain syscall wrapper with no pointer arguments.
        let r = unsafe { MsgSendPulse(coid, priority, c_int::from(code), value) };
        if r == -1 {
            Err(last_errno())
        } else {
            Ok(())
        }
    }
}
