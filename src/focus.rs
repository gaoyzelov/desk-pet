//! Automatic focus uses only elapsed time and Windows' input-idle duration.
use std::time::Duration;

const WORK_SESSION: Duration = Duration::from_secs(20 * 60);
const BREAK: Duration = Duration::from_secs(3 * 60);

#[derive(Default)]
pub struct Focus {
    manual: bool,
    automatic: bool,
    working: Duration,
}

impl Focus {
    pub fn active(&self) -> bool {
        self.manual || self.automatic
    }

    /// A manual exit resets the timer, even if auto-focus is still enabled.
    pub fn set_manual(&mut self, enabled: bool) {
        *self = Self {
            manual: enabled,
            ..Self::default()
        };
    }

    pub fn observe(&mut self, enabled: bool, elapsed: Duration, idle: Duration) -> bool {
        let before = self.active();
        if !enabled || idle >= BREAK {
            self.working = Duration::ZERO;
            self.automatic = false;
        } else if !self.manual && idle < Duration::from_secs(60) {
            self.working = (self.working + elapsed).min(WORK_SESSION);
            self.automatic = self.working == WORK_SESSION;
        }
        before != self.active()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_pauses_do_not_count_as_work_or_end_a_session() {
        let mut focus = Focus::default();
        let minute = Duration::from_secs(60);
        assert!(!focus.observe(true, WORK_SESSION - minute, Duration::ZERO));
        assert!(!focus.observe(true, minute, minute));
        assert!(focus.observe(true, minute, Duration::ZERO));
        assert!(!focus.observe(true, minute, minute));
        assert!(focus.observe(true, BREAK, BREAK));
        assert!(!focus.active());
    }

    #[test]
    fn explicit_choice_overrides_the_automatic_timer() {
        let mut focus = Focus::default();
        assert!(focus.observe(true, WORK_SESSION, Duration::ZERO));
        focus.set_manual(false);
        assert!(!focus.observe(true, Duration::from_secs(1), Duration::ZERO));
        assert!(!focus.active());
        focus.set_manual(true);
        focus.observe(false, BREAK, BREAK);
        assert!(focus.active());
    }

    #[test]
    fn disabling_automatic_focus_releases_an_automatic_session() {
        let mut focus = Focus::default();
        focus.observe(true, WORK_SESSION, Duration::ZERO);
        assert!(focus.observe(false, Duration::ZERO, Duration::ZERO));
        assert!(!focus.active());
    }
}
