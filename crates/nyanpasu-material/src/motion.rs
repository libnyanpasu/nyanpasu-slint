//! Presence state machine and directional reveal helpers for native overlay
//! windows (`Menu`, `Toast`, and host floating widgets).
//!
//! Frameless OS windows cannot animate their own exit once `window.hide()` is
//! called. [`WindowPresence`] coordinates the enter/exit phases with a
//! monotonic generation counter so stale exit timers never hide a freshly
//! re-opened window.

use std::time::Duration;

/// Mirrors `Motion.popup-enter` (`standard-fast-spatial`, 167.93ms).
pub const POPUP_ENTER_DURATION: Duration = Duration::from_millis(168);

/// Mirrors `Motion.popup-exit` (`fast-effects`, 101.93ms).
pub const POPUP_EXIT_DURATION: Duration = Duration::from_millis(102);

/// Subtle logical slide offset for cascading menus and tray popups.
pub const MENU_SLIDE_DISTANCE: f32 = 10.0;

/// Subtle logical slide offset for bottom toasts.
pub const TOAST_SLIDE_DISTANCE: f32 = 12.0;

/// Which direction a popup glides toward as it reveals.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum RevealDirection {
    #[default]
    None,
    /// Opens below its anchor (e.g. macOS menu bar): starts above and glides down.
    Down,
    /// Opens above its anchor (e.g. Windows taskbar / bottom toast): starts below and glides up.
    Up,
    /// Submenu opens to the right of its parent: starts left and glides right.
    Right,
    /// Submenu flips to the left of its parent: starts right and glides left.
    Left,
}

impl RevealDirection {
    /// Initial `(dx, dy)` offset in logical pixels before the popup settles at
    /// `(0, 0)`.
    #[must_use]
    pub fn slide_offset(self, distance: f32) -> (f32, f32) {
        match self {
            Self::None => (0.0, 0.0),
            Self::Down => (0.0, -distance),
            Self::Up => (0.0, distance),
            Self::Right => (-distance, 0.0),
            Self::Left => (distance, 0.0),
        }
    }
}

/// Lifecycle phase of an animated overlay window.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum PresencePhase {
    #[default]
    Hidden,
    Entering,
    Visible,
    Exiting,
}

/// Generation-guarded presence state machine for a single native overlay
/// window.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct WindowPresence {
    phase: PresencePhase,
    generation: u64,
}

impl WindowPresence {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            phase: PresencePhase::Hidden,
            generation: 0,
        }
    }

    #[must_use]
    pub const fn phase(&self) -> PresencePhase {
        self.phase
    }

    #[must_use]
    pub const fn generation(&self) -> u64 {
        self.generation
    }

    #[must_use]
    pub const fn is_active(&self) -> bool {
        matches!(self.phase, PresencePhase::Entering | PresencePhase::Visible)
    }

    #[must_use]
    pub const fn is_exiting(&self) -> bool {
        matches!(self.phase, PresencePhase::Exiting)
    }

    /// Starts (or restarts) an entrance transition. Bumps the generation so any
    /// in-flight exit timer becomes stale and will be ignored.
    pub fn begin_enter(&mut self) -> u64 {
        self.generation = self.generation.wrapping_add(1);
        self.phase = PresencePhase::Entering;
        self.generation
    }

    /// Completes the entrance transition if `generation` is still current.
    pub fn mark_visible(&mut self, generation: u64) -> bool {
        if self.generation == generation && self.phase == PresencePhase::Entering {
            self.phase = PresencePhase::Visible;
            true
        } else {
            false
        }
    }

    /// Begins an exit transition. Returns `None` if already hidden or exiting.
    /// When `reduced_motion` is true, immediately transitions to
    /// [`PresencePhase::Hidden`] and returns `Duration::ZERO` so callers can
    /// hide synchronously without a timer.
    pub fn begin_exit(&mut self, reduced_motion: bool) -> Option<(u64, Duration)> {
        if matches!(self.phase, PresencePhase::Hidden | PresencePhase::Exiting) {
            return None;
        }
        self.generation = self.generation.wrapping_add(1);
        if reduced_motion {
            self.phase = PresencePhase::Hidden;
            Some((self.generation, Duration::ZERO))
        } else {
            self.phase = PresencePhase::Exiting;
            Some((self.generation, POPUP_EXIT_DURATION))
        }
    }

    /// Finishes an exit transition when its timer fires. Returns `true` only if
    /// `generation` still matches and the caller should now hide the OS window.
    pub fn finish_exit(&mut self, generation: u64) -> bool {
        if self.generation == generation && self.phase == PresencePhase::Exiting {
            self.phase = PresencePhase::Hidden;
            true
        } else {
            false
        }
    }

    /// Immediately resets to [`PresencePhase::Hidden`] and invalidates all
    /// outstanding timers (for example on `Drop`).
    pub fn force_hidden(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.phase = PresencePhase::Hidden;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reveal_direction_produces_expected_slide_offsets() {
        assert_eq!(RevealDirection::Down.slide_offset(10.0), (0.0, -10.0));
        assert_eq!(RevealDirection::Up.slide_offset(10.0), (0.0, 10.0));
        assert_eq!(RevealDirection::Right.slide_offset(10.0), (-10.0, 0.0));
        assert_eq!(RevealDirection::Left.slide_offset(10.0), (10.0, 0.0));
        assert_eq!(RevealDirection::None.slide_offset(10.0), (0.0, 0.0));
    }

    #[test]
    fn enter_exit_and_finish_lifecycle() {
        let mut presence = WindowPresence::new();
        assert_eq!(presence.phase(), PresencePhase::Hidden);
        assert_eq!(presence.begin_exit(false), None);

        let enter_gen = presence.begin_enter();
        assert_eq!(presence.phase(), PresencePhase::Entering);
        assert!(presence.mark_visible(enter_gen));
        assert_eq!(presence.phase(), PresencePhase::Visible);

        let (exit_gen, delay) = presence.begin_exit(false).unwrap();
        assert_eq!(delay, POPUP_EXIT_DURATION);
        assert_eq!(presence.phase(), PresencePhase::Exiting);
        // Second exit while already exiting is a no-op.
        assert_eq!(presence.begin_exit(false), None);

        assert!(presence.finish_exit(exit_gen));
        assert_eq!(presence.phase(), PresencePhase::Hidden);
    }

    #[test]
    fn reentering_invalidates_stale_exit_timer() {
        let mut presence = WindowPresence::new();
        presence.begin_enter();
        let (stale_exit_gen, _) = presence.begin_exit(false).unwrap();
        assert!(presence.is_exiting());

        // Re-open before the exit timer fires.
        let new_enter_gen = presence.begin_enter();
        assert!(presence.is_active());
        assert!(!presence.finish_exit(stale_exit_gen));
        assert_eq!(presence.phase(), PresencePhase::Entering);
        assert!(presence.mark_visible(new_enter_gen));
        assert_eq!(presence.phase(), PresencePhase::Visible);
    }

    #[test]
    fn reduced_motion_exits_immediately() {
        let mut presence = WindowPresence::new();
        presence.begin_enter();
        let (_, delay) = presence.begin_exit(true).unwrap();
        assert_eq!(delay, Duration::ZERO);
        assert_eq!(presence.phase(), PresencePhase::Hidden);
    }
}
