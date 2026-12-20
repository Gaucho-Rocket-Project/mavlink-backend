//! Error types for MAVLink communication.

use mavlink::error::{MessageReadError, MessageWriteError};

use std::{error::Error, fmt, io};

/// Errors that may occur during MAVLink communication.
#[derive(Debug)]
pub enum MavlinkError {
    /// An underlying transport operation failed.
    Transport(io::Error),

    /// A MAVLink message could not be serialized.
    Encode(MessageWriteError),

    /// A MAVLink message could not be deserialized.
    Decode(MessageReadError),

    /// A blocking receive operation timed out.
    Timeout,

    /// No incoming data is currently available.
    WouldBlock,

    /// The transport did not transmit the entire frame.
    IncompleteWrite {
        /// Expected number of bytes.
        expected: usize,

        /// Actual number of bytes written.
        actual: usize,
    },

    /// The encoder mutex was poisoned by a thread panic.
    LockPoisoned,
}

impl fmt::Display for MavlinkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Transport(err) => {
                write!(f, "Transport error: {}", err)
            }

            Self::Encode(err) => {
                write!(f, "Encoding error: {}", err)
            }

            Self::Decode(err) => {
                write!(f, "Decoding error: {}", err)
            }

            Self::Timeout => {
                write!(f, "Receive operation timed out")
            }

            Self::WouldBlock => {
                write!(f, "No data available")
            }

            Self::IncompleteWrite { expected, actual } => {
                write!(
                    f,
                    "Incomplete write: expected {} bytes, wrote {}",
                    expected, actual
                )
            }

            Self::LockPoisoned => {
                write!(f, "MAVLink encoder mutex is poisoned")
            }
        }
    }
}

impl Error for MavlinkError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Transport(err) => Some(err),
            Self::Encode(err) => Some(err),
            Self::Decode(err) => Some(err),
            _ => None,
        }
    }
}

impl From<io::Error> for MavlinkError {
    fn from(err: io::Error) -> Self {
        match err.kind() {
            io::ErrorKind::TimedOut => Self::Timeout,
            io::ErrorKind::WouldBlock => Self::WouldBlock,
            _ => Self::Transport(err),
        }
    }
}

impl From<MessageWriteError> for MavlinkError {
    fn from(err: MessageWriteError) -> Self {
        Self::Encode(err)
    }
}

impl From<MessageReadError> for MavlinkError {
    fn from(err: MessageReadError) -> Self {
        Self::Decode(err)
    }
}
