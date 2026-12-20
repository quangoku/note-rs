//! Decides when to write to disk: shortly after the last change, so typing
//! doesn't write the file on every keystroke.

use std::time::{Duration, Instant};

pub struct AutoSave {
    delay: Duration,
    pending_since: Option<Instant>,
}

impl AutoSave {
    pub fn new(delay: Duration) -> Self {
        Self {
            delay,
            pending_since: None,
        }
    }

    /// Records a change. The save waits until `delay` has passed with no
    /// further changes.
    pub fn changed(&mut self, now: Instant) {
        self.pending_since = Some(now);
    }

    /// How long until a save is due, if one is pending.
    pub fn time_left(&self, now: Instant) -> Option<Duration> {
        self.pending_since.map(|since| {
            self.delay
                .saturating_sub(now.saturating_duration_since(since))
        })
    }

    /// Returns true (once) when a pending save is due.
    pub fn take_due(&mut self, now: Instant) -> bool {
        if self.time_left(now) == Some(Duration::ZERO) {
            self.pending_since = None;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waits_for_quiet_period() {
        let delay = Duration::from_millis(500);
        let start = Instant::now();
        let mut save = AutoSave::new(delay);
        assert!(!save.take_due(start));

        save.changed(start);
        assert!(!save.take_due(start + Duration::from_millis(400)));

        save.changed(start + Duration::from_millis(400));
        assert!(!save.take_due(start + Duration::from_millis(800)));
        assert!(save.take_due(start + Duration::from_millis(900)));
        assert_eq!(save.time_left(start + Duration::from_millis(900)), None);
    }
}
