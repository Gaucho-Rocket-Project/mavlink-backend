//! MAVLink 2 message serialization.

use mavlink::MavHeader;
use mavlink::Message;
use mavlink::error::MessageWriteError;

/// Encodes strongly typed MAVLink messages into binary frames.
///
/// Maintains the sender's identity and packet sequence number.
/// The encoded frames can be transmitted using any transport.
#[derive(Debug)]
pub struct MavlinkEncoder {
    system_id: u32,
    component_id: u8,
    sequence: u8,
}

impl MavlinkEncoder {
    /// Creates a new MAVLink encoder.
    ///
    /// The packet sequence number is initialized to zero.
    ///
    /// # Arguments
    ///
    /// * `system_id` - The sending system's identifier.
    /// * `component_id` - The sending component's identifier.
    pub fn new(system_id: u32, component_id: u8) -> Self {
        Self {
            system_id,
            component_id,
            sequence: 0,
        }
    }

    /// Serializes a message from any supported MAVLink dialect
    /// into a MAVLink 2 frame.
    ///
    /// The sequence number increments after successful encoding.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageWriteError`] if serialization fails.
    pub fn encode<M: Message>(&mut self, message: &M) -> Result<Vec<u8>, MessageWriteError> {
        let header = MavHeader {
            system_id: self.system_id,
            component_id: self.component_id,
            sequence: self.sequence,
        };

        let mut buffer = Vec::new();

        mavlink::write_v2_msg(&mut buffer, header, message)?;

        self.sequence = self.sequence.wrapping_add(1);

        Ok(buffer)
    }

    /// Returns the sequence number for the next encoded frame.
    pub fn sequence(&self) -> u8 {
        self.sequence
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mavlink::dialects::common::*;

    #[test]
    fn encode_heartbeat() {
        let mut encoder = MavlinkEncoder::new(250, 1);

        let heartbeat = MavMessage::HEARTBEAT(HEARTBEAT_DATA {
            custom_mode: 0,
            mavtype: MavType::MAV_TYPE_GCS,
            autopilot: MavAutopilot::MAV_AUTOPILOT_INVALID,
            base_mode: MavModeFlag::empty(),
            system_status: MavState::MAV_STATE_ACTIVE,
            mavlink_version: 3,
        });

        let expected = [
            0xFD, 0x09, 0x00, 0x00, 0x00, 0xFA, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x06, 0x08, 0x00, 0x04, 0x03, 0xFC, 0x42,
        ];

        let frame = encoder.encode(&heartbeat).unwrap();

        assert_eq!(frame, expected);
        assert_eq!(encoder.sequence(), 1);
    }
}
