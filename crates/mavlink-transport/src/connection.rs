//! MAVLink communication activity monitoring.

use std::time::Duration;

/// Represents the observed activity of a MAVLink session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionStatus {
    /// Waiting for the first valid MAVLink message.
    AwaitingData,

    /// Valid messages have been received recently.
    Active,

    /// No valid messages have been received within
    /// the configured inactivity interval.
    Stale,

    /// The background receive worker is not running.
    Stopped,
}

impl ConnectionStatus {
    /// Determines the current status from receive activity.
    pub(crate) fn from_activity(
        running: bool,
        last_rx_age: Option<Duration>,
        stale_after: Duration,
    ) -> Self {
        if !running {
            return Self::Stopped;
        }

        match last_rx_age {
            None => Self::AwaitingData,

            Some(age) if age < stale_after => Self::Active,

            Some(_) => Self::Stale,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const THRESHOLD: Duration = Duration::from_secs(3);

    #[test]
    fn awaiting_first_message() {
        assert_eq!(
            ConnectionStatus::from_activity(true, None, THRESHOLD,),
            ConnectionStatus::AwaitingData,
        );
    }

    #[test]
    fn recent_message_is_active() {
        assert_eq!(
            ConnectionStatus::from_activity(true, Some(Duration::from_secs(1)), THRESHOLD,),
            ConnectionStatus::Active,
        );
    }

    #[test]
    fn old_message_is_stale() {
        assert_eq!(
            ConnectionStatus::from_activity(true, Some(Duration::from_secs(5)), THRESHOLD,),
            ConnectionStatus::Stale,
        );
    }

    #[test]
    fn threshold_boundary_is_stale() {
        assert_eq!(
            ConnectionStatus::from_activity(true, Some(THRESHOLD), THRESHOLD,),
            ConnectionStatus::Stale,
        );
    }

    #[test]
    fn stopped_worker_takes_priority() {
        assert_eq!(
            ConnectionStatus::from_activity(false, Some(Duration::ZERO), THRESHOLD,),
            ConnectionStatus::Stopped,
        );
    }
}
