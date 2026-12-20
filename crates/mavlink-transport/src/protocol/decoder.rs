//! MAVLink message deserialization.

use mavlink::error::MessageReadError;
use mavlink::{MavHeader, MavlinkReader, MavlinkVersion, Message};

/// Decodes binary MAVLink frames into strongly typed messages.
#[derive(Debug, Default)]
pub struct MavlinkDecoder;

impl MavlinkDecoder {
    /// Creates a new MAVLink decoder.
    pub fn new() -> Self {
        Self
    }

    /// Deserializes a MAVLink 2 frame using the specified dialect.
    ///
    /// # Type Parameters
    ///
    /// * `M` - A MAVLink message enum implementing [`Message`].
    ///
    /// # Arguments
    ///
    /// * `data` - The binary MAVLink frame.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageReadError`] if the frame cannot
    /// be decoded using the specified dialect.
    pub fn decode<M: Message>(&self, data: &[u8]) -> Result<(MavHeader, M), MessageReadError> {
        let mut reader = MavlinkReader::new(data);

        reader.read_message::<M>(MavlinkVersion::V2)
    }
}
