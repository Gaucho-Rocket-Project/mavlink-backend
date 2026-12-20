//! MAVLink 2 byte stream framing.

use std::io;

/// MAVLink 2 start-of-frame marker.
const MAGIC: u8 = 0xFD;

/// MAVLink 2 header length.
const HEADER_LEN: usize = 10;

/// MAVLink checksum length.
const CHECKSUM_LEN: usize = 2;

/// Maximum number of buffered bytes.
const MAX_BUFFER_LEN: usize = 4096;

/// Buffers byte streams and extracts complete
/// candidate MAVLink 2 frames.
///
/// Only unsigned MAVLink 2 framing is supported.
///
/// Checksum and payload validation are the responsibility
/// of the MAVLink decoder.
#[derive(Debug, Default)]
pub struct MavlinkFrameBuffer {
    buffer: Vec<u8>,
}

impl MavlinkFrameBuffer {
    /// Creates an empty frame buffer.
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends incoming bytes to the buffer.
    ///
    /// # Errors
    ///
    /// Returns an error if the maximum buffer
    /// capacity would be exceeded.
    pub fn push(&mut self, data: &[u8]) -> io::Result<()> {
        if data.len() > MAX_BUFFER_LEN - self.buffer.len() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "MAVLink frame buffer capacity exceeded",
            ));
        }

        self.buffer.extend_from_slice(data);

        Ok(())
    }

    /// Extracts the next complete candidate frame.
    ///
    /// Returns `None` when additional bytes are needed.
    /// Bytes preceding a start marker are discarded.
    pub fn next_frame(&mut self) -> Option<Vec<u8>> {
        loop {
            let start = match self.buffer.iter().position(|&byte| byte == MAGIC) {
                Some(position) => position,

                None => {
                    self.buffer.clear();
                    return None;
                }
            };

            self.buffer.drain(..start);

            if self.buffer.len() < HEADER_LEN {
                return None;
            }

            // Reject signed frames and unsupported flags.
            if self.buffer[2] != 0 {
                self.buffer.drain(..1);
                continue;
            }

            let payload_len = self.buffer[1] as usize;

            let frame_len = HEADER_LEN + payload_len + CHECKSUM_LEN;

            if self.buffer.len() < frame_len {
                return None;
            }

            return Some(self.buffer.drain(..frame_len).collect());
        }
    }

    /// Returns the number of buffered bytes.
    pub fn buffered_len(&self) -> usize {
        self.buffer.len()
    }

    /// Discards all buffered data.
    pub fn clear(&mut self) {
        self.buffer.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: [u8; 21] = [
        0xFD, 0x09, 0x00, 0x00, 0x00, 0xFA, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x06,
        0x08, 0x00, 0x04, 0x03, 0xFC, 0x42,
    ];

    #[test]
    fn complete_frame() {
        let mut buffer = MavlinkFrameBuffer::new();

        buffer.push(&FRAME).unwrap();

        assert_eq!(buffer.next_frame(), Some(FRAME.to_vec()));
        assert_eq!(buffer.buffered_len(), 0);
    }

    #[test]
    fn fragmented_frame() {
        let mut buffer = MavlinkFrameBuffer::new();

        buffer.push(&FRAME[..5]).unwrap();
        assert!(buffer.next_frame().is_none());

        buffer.push(&FRAME[5..15]).unwrap();
        assert!(buffer.next_frame().is_none());

        buffer.push(&FRAME[15..]).unwrap();

        assert_eq!(buffer.next_frame(), Some(FRAME.to_vec()));
        assert_eq!(buffer.buffered_len(), 0);
    }

    #[test]
    fn multiple_frames() {
        let mut buffer = MavlinkFrameBuffer::new();

        buffer.push(&FRAME).unwrap();
        buffer.push(&FRAME).unwrap();

        assert_eq!(buffer.next_frame(), Some(FRAME.to_vec()));
        assert_eq!(buffer.next_frame(), Some(FRAME.to_vec()));

        assert!(buffer.next_frame().is_none());
    }

    #[test]
    fn byte_by_byte() {
        let mut buffer = MavlinkFrameBuffer::new();

        for &byte in &FRAME[..20] {
            buffer.push(&[byte]).unwrap();
            assert!(buffer.next_frame().is_none());
        }

        buffer.push(&FRAME[20..]).unwrap();

        assert_eq!(buffer.next_frame(), Some(FRAME.to_vec()));
    }

    #[test]
    fn leading_noise() {
        let mut buffer = MavlinkFrameBuffer::new();

        buffer.push(&[0x01, 0x02, 0x03]).unwrap();
        buffer.push(&FRAME).unwrap();

        assert_eq!(buffer.next_frame(), Some(FRAME.to_vec()));
    }

    #[test]
    fn buffer_overflow() {
        let mut buffer = MavlinkFrameBuffer::new();

        let data = vec![0u8; MAX_BUFFER_LEN + 1];

        assert!(buffer.push(&data).is_err());
        assert_eq!(buffer.buffered_len(), 0);
    }
}
