//! Background MAVLink message reception.

use crate::{MavlinkClient, MavlinkError, Transport};
use mavlink::{MavHeader, Message};
use std::time::Instant;
use std::{
    io,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc::{self, Receiver, TryRecvError, TrySendError},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

/// An event produced by a background receive worker.
#[derive(Debug)]
pub enum ReceiveEvent<M> {
    /// A successfully decoded MAVLink message.
    Message {
        /// Header of the received message.
        header: MavHeader,

        /// Decoded message payload.
        message: M,
    },

    /// An error encountered during reception.
    Error(MavlinkError),
}

/// A background worker that receives MAVLink messages.
///
/// Incoming messages are published through a bounded
/// channel, allowing applications to consume them
/// independently of the underlying transport.
pub struct ReceiveWorker<M> {
    receiver: Receiver<ReceiveEvent<M>>,
    running: Arc<AtomicBool>,
    dropped: Arc<AtomicU64>,
    handle: Option<JoinHandle<()>>,
    last_rx: Arc<Mutex<Option<Instant>>>,
}

impl<M> ReceiveWorker<M>
where
    M: Message + Send + Sync + 'static,
{
    /// Starts a background MAVLink receive worker.
    ///
    /// # Arguments
    ///
    /// * `client` - Shared MAVLink communication client.
    /// * `capacity` - Maximum number of queued events.
    ///
    /// # Requirements
    ///
    /// The transport must use nonblocking reception or
    /// a finite read timeout so the worker can terminate.
    ///
    /// # Errors
    ///
    /// Returns an error if the thread cannot be created
    /// or the channel capacity is zero.
    pub fn start<T>(client: Arc<MavlinkClient<T, M>>, capacity: usize) -> io::Result<Self>
    where
        T: Transport + 'static,
    {
        if capacity == 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Channel capacity must be greater than zero",
            ));
        }

        let (sender, receiver) = mpsc::sync_channel(capacity);

        let running = Arc::new(AtomicBool::new(true));
        let dropped = Arc::new(AtomicU64::new(0));

        let thread_running = Arc::clone(&running);
        let thread_dropped = Arc::clone(&dropped);

        let last_rx = Arc::new(Mutex::new(None));
        let thread_last_rx = Arc::clone(&last_rx);

        let handle = thread::Builder::new()
            .name("mavlink-rx".into())
            .spawn(move || {
                while thread_running.load(Ordering::Relaxed) {
                    let (event, fatal) = match client.receive() {
                        Ok((header, message)) => {
                            {
                                let mut timestamp =
                                    thread_last_rx.lock().unwrap_or_else(|err| err.into_inner());

                                *timestamp = Some(Instant::now());
                            }

                            (ReceiveEvent::Message { header, message }, false)
                        }

                        Err(MavlinkError::Timeout) | Err(MavlinkError::WouldBlock) => {
                            thread::sleep(Duration::from_millis(5));
                            continue;
                        }

                        Err(err @ MavlinkError::Decode(_)) => (ReceiveEvent::Error(err), false),

                        Err(err) => (ReceiveEvent::Error(err), true),
                    };

                    match sender.try_send(event) {
                        Ok(()) => {}

                        Err(TrySendError::Full(_)) => {
                            thread_dropped.fetch_add(1, Ordering::Relaxed);
                        }

                        Err(TrySendError::Disconnected(_)) => {
                            break;
                        }
                    }

                    if fatal {
                        break;
                    }
                }

                thread_running.store(false, Ordering::Relaxed);
            })?;

        Ok(Self {
            receiver,
            running,
            dropped,
            handle: Some(handle),
            last_rx,
        })
    }

    /// Attempts to retrieve an incoming event without blocking.
    ///
    /// # Errors
    ///
    /// Returns an error if no event is available or the
    /// worker's sending channel has disconnected.
    pub fn try_recv(&self) -> Result<ReceiveEvent<M>, TryRecvError> {
        self.receiver.try_recv()
    }

    /// Returns whether the receive worker is running.
    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
            && self
                .handle
                .as_ref()
                .is_some_and(|handle| !handle.is_finished())
    }

    /// Returns the number of events dropped because
    /// the receive channel was full.
    pub fn dropped_events(&self) -> u64 {
        self.dropped.load(Ordering::Relaxed)
    }

    /// Requests that the background worker terminate.
    pub fn request_stop(&self) {
        self.running.store(false, Ordering::Relaxed);
    }

    /// Stops the background worker and waits for it to exit.
    ///
    /// The transport must have a finite read timeout or
    /// use nonblocking reception.
    ///
    /// # Errors
    ///
    /// Returns an error if the worker thread panicked.
    pub fn stop(mut self) -> thread::Result<()> {
        self.request_stop();

        if let Some(handle) = self.handle.take() {
            handle.join()?;
        }

        Ok(())
    }

    /// Returns the timestamp of the most recently decoded
    /// MAVLink message.
    ///
    /// Returns `None` if no valid message has been received.
    pub fn last_received_at(&self) -> Option<Instant> {
        let timestamp = self.last_rx.lock().unwrap_or_else(|err| err.into_inner());

        *timestamp
    }
}

impl<M> Drop for ReceiveWorker<M> {
    fn drop(&mut self) {
        self.running.store(false, Ordering::Relaxed);
    }
}
