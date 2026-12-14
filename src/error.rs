use std::fmt;

/// Errors returned by the safe wrappers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// The operating system returned `errno` (QNX) or an equivalent code (mock).
    Os(i32),
    /// The channel was destroyed while an operation was waiting on it.
    Closed,
    /// A received message did not fit into the caller's buffer.
    BufferTooSmall { needed: usize, available: usize },
}

/// `errno` values used by the mock backend (same numbers QNX uses).
pub mod errno {
    pub const EIO: i32 = 5;
    pub const EBADF: i32 = 9;
    pub const EINVAL: i32 = 22;
    pub const EMSGSIZE: i32 = 90;
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Os(e) => write!(f, "OS error {e}"),
            Error::Closed => write!(f, "channel closed"),
            Error::BufferTooSmall { needed, available } => {
                write!(
                    f,
                    "message of {needed} bytes does not fit in {available}-byte buffer"
                )
            }
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;
