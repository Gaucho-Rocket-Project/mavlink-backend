//! A transport-independent MAVLink communication library.
//!
//! Provides MAVLink message encoding, decoding, and
//! communication through interchangeable transports.
//!
//! # Supported Transports
//!
//! - Ethernet (UDP)
//! - LoRa (planned)
//!
//! # Protocol Support
//!
//! - MAVLink 2 serialization and deserialization
//! - Automatic sequence number management
//! - CRC generation and validation
//! - Generic MAVLink dialect support

pub mod client;
pub use client::MavlinkClient;

pub mod error;
pub use error::MavlinkError;

pub mod protocol;
pub use protocol::{MavlinkDecoder, MavlinkEncoder};

pub mod transport;
pub use transport::{
    EthernetTransport, SerialConfig, SerialDevice, SerialTransport, Transport, available_usb_ports,
};

// Standard MAVLink dialect.
pub use mavlink::dialects::common;
pub use mavlink::dialects::common::MavMessage;
pub use mavlink::{MavHeader, Message}; // Core MAVLink types.

pub mod worker;
pub use worker::{ReceiveEvent, ReceiveWorker};

pub mod session;
pub use session::MavlinkSession;

pub mod connection;
pub use connection::ConnectionStatus;

pub mod stats;
pub use stats::MavlinkStats;
