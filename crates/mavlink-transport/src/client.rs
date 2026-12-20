//! High-level MAVLink communication client.

use crate::{
    error::MavlinkError,
    protocol::{MavlinkDecoder, MavlinkEncoder},
    stats::{MavlinkStats, StatsCounters},
    transport::Transport,
};
use mavlink::{MavHeader, Message};
use std::{
    marker::PhantomData,
    sync::{Mutex, atomic::Ordering},
};

/// A MAVLink client generic over its communication
/// transport and message dialect.
///
/// # Type Parameters
///
/// * `T` - The underlying communication transport.
/// * `M` - The MAVLink message dialect.
pub struct MavlinkClient<T: Transport, M: Message = mavlink::dialects::common::MavMessage> {
    transport: T,
    encoder: Mutex<MavlinkEncoder>,
    decoder: MavlinkDecoder,
    marker: PhantomData<M>,
    stats: StatsCounters,
}

impl<T: Transport, M: Message> MavlinkClient<T, M> {
    /// Creates a client using the specified transport and dialect.
    pub fn new(transport: T, system_id: u32, component_id: u8) -> Self {
        Self {
            transport,
            encoder: Mutex::new(MavlinkEncoder::new(system_id, component_id)),
            decoder: MavlinkDecoder::new(),
            marker: PhantomData,
            stats: StatsCounters::default(),
        }
    }

    /// Serializes and transmits a MAVLink message.
    /// Encodes and transmits a message while holding
    /// the encoder mutex.
    /// Updates transmission statistics after each operation.
    ///
    /// # Errors
    ///
    /// Returns an error if encoding, transmission,
    /// or mutex acquisition fails.
    pub fn send(&self, message: &M) -> Result<usize, MavlinkError> {
        let result = {
            let mut encoder = self
                .encoder
                .lock()
                .map_err(|_| MavlinkError::LockPoisoned)?;

            let frame = encoder.encode(message)?;

            let size = self.transport.send(&frame)?;

            self.stats
                .tx_bytes
                .fetch_add(size as u64, Ordering::Relaxed);

            if size != frame.len() {
                return Err(MavlinkError::IncompleteWrite {
                    expected: frame.len(),
                    actual: size,
                });
            }

            Ok(size)
        };

        match &result {
            Ok(_) => {
                self.stats.tx_messages.fetch_add(1, Ordering::Relaxed);
            }

            Err(_) => {
                self.stats.tx_errors.fetch_add(1, Ordering::Relaxed);
            }
        }

        result
    }

    /// Receives and decodes an incoming MAVLink message.
    ///
    /// Updates packet, byte, decoding, and error statistics.
    ///
    /// # Blocking
    ///
    /// May block depending on the underlying transport.
    ///
    /// # Errors
    ///
    /// Returns an error if reception or decoding fails.
    pub fn receive(&self) -> Result<(MavHeader, M), MavlinkError> {
        let mut buffer = [0u8; 1024];

        let size = match self.transport.receive(&mut buffer) {
            Ok(size) => size,

            Err(err) => {
                let error = MavlinkError::from(err);

                if !matches!(&error, MavlinkError::Timeout | MavlinkError::WouldBlock) {
                    self.stats.rx_errors.fetch_add(1, Ordering::Relaxed);
                }

                return Err(error);
            }
        };

        self.stats.rx_packets.fetch_add(1, Ordering::Relaxed);

        self.stats
            .rx_bytes
            .fetch_add(size as u64, Ordering::Relaxed);

        match self.decoder.decode::<M>(&buffer[..size]) {
            Ok(message) => {
                self.stats.rx_messages.fetch_add(1, Ordering::Relaxed);

                Ok(message)
            }

            Err(err) => {
                self.stats.decode_errors.fetch_add(1, Ordering::Relaxed);

                Err(err.into())
            }
        }
    }

    /// Returns a reference to the underlying transport.
    pub fn transport(&self) -> &T {
        &self.transport
    }

    /// Returns a mutable reference to the underlying transport.
    pub fn transport_mut(&mut self) -> &mut T {
        &mut self.transport
    }

    /// Consumes the client and returns its transport.
    pub fn into_transport(self) -> T {
        self.transport
    }

    /// Returns the next outgoing packet sequence number.
    ///
    /// # Errors
    ///
    /// Returns an error if the encoder mutex is poisoned.
    pub fn sequence(&self) -> Result<u8, MavlinkError> {
        let encoder = self
            .encoder
            .lock()
            .map_err(|_| MavlinkError::LockPoisoned)?;

        Ok(encoder.sequence())
    }

    /// Returns a snapshot of communication statistics.
    ///
    /// Counters are loaded independently and may change
    /// during snapshot creation.
    pub fn stats(&self) -> MavlinkStats {
        self.stats.snapshot()
    }
}
