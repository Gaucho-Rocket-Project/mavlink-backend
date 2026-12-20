//! High-level MAVLink communication session.

use crate::{
    MavlinkClient, MavlinkError, ReceiveEvent, ReceiveWorker, Transport,
    connection::ConnectionStatus, stats::MavlinkStats,
};
use mavlink::Message;
use std::{
    io,
    sync::{Arc, mpsc::TryRecvError},
    thread,
    time::{Duration, Instant},
};

/// Manages a MAVLink communication session.
///
/// Combines a thread-safe MAVLink client with a background
/// receive worker and a bounded event queue.
///
/// # Type Parameters
///
/// * `T` - The underlying communication transport.
/// * `M` - The MAVLink message dialect.
pub struct MavlinkSession<T: Transport, M: Message = mavlink::dialects::common::MavMessage> {
    client: Arc<MavlinkClient<T, M>>,
    worker: ReceiveWorker<M>,
}

impl<T, M> MavlinkSession<T, M>
where
    T: Transport + 'static,
    M: Message + Send + Sync + 'static,
{
    /// Starts a new MAVLink communication session.
    ///
    /// Creates the client and starts a background
    /// receive worker.
    ///
    /// # Arguments
    ///
    /// * `transport` - Underlying communication transport.
    /// * `system_id` - Local MAVLink system identifier.
    /// * `component_id` - Local component identifier.
    /// * `capacity` - Maximum number of queued events.
    ///
    /// # Requirements
    ///
    /// The transport must use nonblocking reception or
    /// a finite read timeout.
    ///
    /// # Errors
    ///
    /// Returns an error if the receive worker cannot
    /// be started.
    pub fn start(
        transport: T,
        system_id: u32,
        component_id: u8,
        capacity: usize,
    ) -> io::Result<Self> {
        let client = Arc::new(MavlinkClient::new(transport, system_id, component_id));
        let worker = ReceiveWorker::start(Arc::clone(&client), capacity)?;

        Ok(Self { client, worker })
    }

    /// Serializes and transmits a MAVLink message.
    ///
    /// Successful transmission does not guarantee
    /// delivery or acknowledgment by the remote peer.
    ///
    /// # Errors
    ///
    /// Returns an error if encoding or transmission fails.
    pub fn send(&self, message: &M) -> Result<usize, MavlinkError> {
        self.client.send(message)
    }

    /// Attempts to retrieve an incoming event without
    /// blocking.
    ///
    /// # Errors
    ///
    /// Returns [`TryRecvError::Empty`] if no event
    /// is available, or [`TryRecvError::Disconnected`]
    /// if the event channel has disconnected.
    pub fn try_recv(&self) -> Result<ReceiveEvent<M>, TryRecvError> {
        self.worker.try_recv()
    }

    /// Returns whether the receive worker is marked
    /// as running.
    ///
    /// This does not indicate remote peer connectivity.
    pub fn is_running(&self) -> bool {
        self.worker.is_running()
    }

    /// Returns the number of discarded receive events.
    ///
    /// Events are discarded when the bounded event
    /// queue reaches its maximum capacity.
    pub fn dropped_events(&self) -> u64 {
        self.worker.dropped_events()
    }

    /// Returns the next outgoing packet sequence number.
    ///
    /// # Errors
    ///
    /// Returns an error if the encoder mutex is poisoned.
    pub fn sequence(&self) -> Result<u8, MavlinkError> {
        self.client.sequence()
    }

    /// Returns a snapshot of the session's communication
    /// statistics.
    pub fn stats(&self) -> MavlinkStats {
        self.client.stats()
    }

    /// Stops the session and waits for the background
    /// receive worker to terminate.
    ///
    /// # Blocking
    ///
    /// May block until the current receive operation
    /// completes.
    ///
    /// # Errors
    ///
    /// Returns an error if the worker thread panicked.
    pub fn stop(self) -> thread::Result<()> {
        self.worker.stop()
    }

    /// Returns the timestamp of the most recent valid
    /// incoming MAVLink message.
    pub fn last_received_at(&self) -> Option<Instant> {
        self.worker.last_received_at()
    }

    /// Returns the elapsed time since the most recent
    /// valid incoming MAVLink message.
    ///
    /// Returns `None` if no valid message has been received.
    pub fn last_received_age(&self) -> Option<Duration> {
        self.last_received_at().map(|timestamp| timestamp.elapsed())
    }

    /// Returns the observed communication status.
    ///
    /// # Arguments
    ///
    /// * `stale_after` - Maximum period of inactivity
    ///   before the session is considered stale.
    ///
    /// # Notes
    ///
    /// This status reflects incoming message activity,
    /// not remote device readiness or physical state.
    pub fn connection_status(&self, stale_after: Duration) -> ConnectionStatus {
        ConnectionStatus::from_activity(self.is_running(), self.last_received_age(), stale_after)
    }
}
