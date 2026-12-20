//! A transport library for MAVLink communication.
//!
//! This library provides a communication interface for sending
//! and receiving MAVLink data across different transports.
//!
//! # Supported Transports
//!
//! - Ethernet (UDP)
//! - LoRa (planned)

use std::io;
pub mod ethernet;
pub use ethernet::EthernetTransport;
pub mod serial;
pub use serial::{SerialConfig, SerialDevice, SerialTransport, available_usb_ports};

/// A thread-safe, bidirectional communication transport.
///
/// Implementations must support concurrent transmission
/// and reception.
pub trait Transport: Send + Sync {
    /// Sends raw binary data to the remote endpoint.
    ///
    /// # Arguments
    ///
    /// * `data` - The bytes to transmit.
    ///
    /// # Returns
    ///
    /// The number of bytes transmitted.
    ///
    /// # Errors
    ///
    /// Returns an [`io::Error`] if transmission fails.
    fn send(&self, data: &[u8]) -> io::Result<usize>;

    /// Receives raw binary data into the provided buffer.
    ///
    /// # Arguments
    ///
    /// * `buffer` - The destination buffer for incoming data.
    ///
    /// # Returns
    ///
    /// The number of bytes written into the buffer.
    ///
    /// # Errors
    ///
    /// Returns an [`io::Error`] if reception fails.
    fn receive(&self, buffer: &mut [u8]) -> io::Result<usize>;
}
