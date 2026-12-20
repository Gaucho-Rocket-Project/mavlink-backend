//! MAVLink communication statistics.

use std::sync::atomic::{AtomicU64, Ordering};

/// A snapshot of MAVLink communication statistics.
///
/// All counters are cumulative over the lifetime
/// of the client.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MavlinkStats {
    /// Number of completely transmitted messages.
    pub tx_messages: u64,

    /// Number of bytes written to the transport.
    pub tx_bytes: u64,

    /// Number of successful transport receive operations.
    pub rx_packets: u64,

    /// Number of successfully decoded messages.
    pub rx_messages: u64,

    /// Number of bytes read from the transport.
    pub rx_bytes: u64,

    /// Number of failed transmission attempts.
    pub tx_errors: u64,

    /// Number of transport reception errors, excluding
    /// timeouts and unavailable data.
    pub rx_errors: u64,

    /// Number of failed message decoding attempts.
    pub decode_errors: u64,
}

/// Internal thread-safe communication counters.
#[derive(Debug, Default)]
pub(crate) struct StatsCounters {
    pub tx_messages: AtomicU64,
    pub tx_bytes: AtomicU64,
    pub rx_packets: AtomicU64,
    pub rx_messages: AtomicU64,
    pub rx_bytes: AtomicU64,
    pub tx_errors: AtomicU64,
    pub rx_errors: AtomicU64,
    pub decode_errors: AtomicU64,
}

impl StatsCounters {
    /// Creates a snapshot of the current counters.
    pub(crate) fn snapshot(&self) -> MavlinkStats {
        MavlinkStats {
            tx_messages: self.tx_messages.load(Ordering::Relaxed),

            tx_bytes: self.tx_bytes.load(Ordering::Relaxed),

            rx_packets: self.rx_packets.load(Ordering::Relaxed),

            rx_messages: self.rx_messages.load(Ordering::Relaxed),

            rx_bytes: self.rx_bytes.load(Ordering::Relaxed),

            tx_errors: self.tx_errors.load(Ordering::Relaxed),

            rx_errors: self.rx_errors.load(Ordering::Relaxed),

            decode_errors: self.decode_errors.load(Ordering::Relaxed),
        }
    }
}
