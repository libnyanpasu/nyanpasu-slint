//! A short message at the bottom of the screen that never takes the focus.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

use i_slint_backend_winit::{EventResult, WinitWindowAccessor as _, winit::event::WindowEvent};
use serde::{Deserialize, Serialize};
use slint::{ComponentHandle as _, PlatformError, SharedString, Timer, TimerMode};

use crate::{
    WindowTheme, apply_glass, apply_theme,
    icon::MenuIcon,
    motion::{TOAST_SLIDE_DISTANCE, WindowPresence},
    placement::{Rect, Size, at_bottom},
    platform::{WindowRole, apply_window_glass, prevent_activation, with_window_role},
    ui,
};

/// How long a toast stays.
pub const TOAST_DURATION: Duration = Duration::from_secs(2);
/// The logical distance between a toast and the bottom of the work area.
const BOTTOM_MARGIN: f32 = 48.0;
/// Pill corner radius of a 56px-tall toast in logical pixels.
const TOAST_CORNER_RADIUS: f32 = 28.0;

/// What a toast says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToastContent {
    pub icon: MenuIcon,
    pub label: String,
    /// Emphasized text after the label, such as the new state; may be empty.
    pub detail: String,
    pub failed: bool,
}

/// Where a toast appears.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ToastPlace {
    /// The usable area of the monitor, in physical desktop pixels.
    pub work_area: Rect,
    /// The scale factor of that monitor.
    pub scale: f32,
}

/// The toast and its window, which exists only while it shows: only a window's
/// first appearance is sure to leave the focus alone. It belongs to the event
/// loop's thread.
pub struct Toast {
    title: SharedString,
    window: Rc<RefCell<Option<ui::ToastWindow>>>,
    /// Where the window belongs.
    position: Rc<Cell<slint::PhysicalPosition>>,
    presence: Rc<Cell<WindowPresence>>,
    timer: Timer,
    reveal_timer: Timer,
    exit_timer: Rc<Timer>,
}

impl Toast {
    /// `title` names its window to the window manager; nothing shows it.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            window: Rc::default(),
            position: Rc::default(),
            presence: Rc::new(Cell::new(WindowPresence::new())),
            timer: Timer::default(),
            reveal_timer: Timer::default(),
            exit_timer: Rc::new(Timer::default()),
        }
    }

    /// Shows `content` for [`TOAST_DURATION`], in place of what still shows.
    pub fn show(
        &self,
        theme: &WindowTheme,
        content: &ToastContent,
        place: ToastPlace,
    ) -> Result<(), PlatformError> {
        let shown = self
            .window
            .borrow()
            .as_ref()
            .map(ui::ToastWindow::clone_strong);
        let window = match &shown {
            Some(window) => window.clone_strong(),
            None => with_window_role(WindowRole::Notification, || {
                let window = ui::ToastWindow::new()?;
                window.set_window_title(self.title.clone());
                window.window();
                Ok::<_, PlatformError>(window)
            })?,
        };
        apply_theme!(&window, ui, theme);
        window.set_symbol(content.icon.into());
        window.set_label(content.label.as_str().into());
        window.set_detail(content.detail.as_str().into());
        window.set_failed(content.failed);

        let (width, height) = (window.get_toast_width(), window.get_toast_height());
        let physical = |logical: f32| (logical * place.scale).round() as i32;
        let rect = at_bottom(
            Size {
                width: physical(width),
                height: physical(height),
            },
            physical(BOTTOM_MARGIN),
            place.work_area,
        );
        let position = slint::PhysicalPosition::new(rect.x, rect.y);
        self.position.set(position);
        window.window().set_position(position);
        window
            .window()
            .set_size(slint::LogicalSize::new(width, height));

        if !self.presence.get().is_active() {
            self.exit_timer.stop();
            self.reveal_timer.stop();
            let mut presence = self.presence.get();
            let generation = presence.begin_enter();
            self.presence.set(presence);

            window.set_enter_y(TOAST_SLIDE_DISTANCE);
            window.set_revealed(false);

            if shown.is_none() {
                window
                    .window()
                    .on_winit_window_event(finish_showing(self.position.clone(), window.as_weak()));
                window.show()?;
                self.window.replace(Some(window.clone_strong()));
            }
            apply_toast_glass(&window);

            let weak_window = window.as_weak();
            let presence_cell = self.presence.clone();
            self.reveal_timer
                .start(TimerMode::SingleShot, Duration::ZERO, move || {
                    let Some(window) = weak_window.upgrade() else {
                        return;
                    };
                    let mut presence = presence_cell.get();
                    if presence.mark_visible(generation) {
                        presence_cell.set(presence);
                        window.set_revealed(true);
                    }
                });
        } else {
            apply_toast_glass(&window);
        }

        let window = self.window.clone();
        let presence = self.presence.clone();
        let exit_timer = self.exit_timer.clone();
        self.timer
            .start(TimerMode::SingleShot, TOAST_DURATION, move || {
                begin_exit(&window, &presence, &exit_timer);
            });
        Ok(())
    }

    pub fn hide(&self) {
        self.timer.stop();
        self.reveal_timer.stop();
        self.exit_timer.stop();
        let mut presence = self.presence.get();
        presence.force_hidden();
        self.presence.set(presence);
        hide_now(&self.window);
    }

    pub fn is_shown(&self) -> bool {
        self.window.borrow().is_some() && self.presence.get().is_active()
    }

    #[cfg(all(test, feature = "testing"))]
    pub(crate) fn window(&self) -> ui::ToastWindow {
        self.window.borrow().as_ref().unwrap().clone_strong()
    }
}

impl Drop for Toast {
    fn drop(&mut self) {
        self.hide();
    }
}

fn apply_toast_glass(window: &ui::ToastWindow) {
    let dark = window.global::<ui::Theme>().get_is_dark();
    if let Some(outcome) = window
        .window()
        .with_winit_window(|w| apply_window_glass(w, dark, TOAST_CORNER_RADIUS))
    {
        apply_glass!(window, ui, outcome);
    }
}

/// Finishes showing the window at `belongs`: Slint has winit create it only
/// after `show`, and its first event is the earliest sign of it.
fn finish_showing(
    belongs: Rc<Cell<slint::PhysicalPosition>>,
    component: slint::Weak<ui::ToastWindow>,
) -> impl FnMut(&slint::Window, &WindowEvent) -> EventResult {
    let mut is_new = true;
    let mut put_back = false;
    move |window, event| {
        if std::mem::take(&mut is_new) {
            window.with_winit_window(prevent_activation);
            if let Some(toast) = component.upgrade() {
                apply_toast_glass(&toast);
            }
        }
        // Some X11 window managers only place a window that is mapped.
        let belongs = belongs.get();
        if let WindowEvent::Moved(position) = event
            && (position.x, position.y) != (belongs.x, belongs.y)
            && !std::mem::replace(&mut put_back, true)
        {
            window.set_position(belongs);
        }
        EventResult::Propagate
    }
}

fn begin_exit(
    window: &Rc<RefCell<Option<ui::ToastWindow>>>,
    presence_cell: &Rc<Cell<WindowPresence>>,
    exit_timer: &Rc<Timer>,
) {
    let reduced_motion = window
        .borrow()
        .as_ref()
        .is_some_and(|w| w.global::<ui::Theme>().get_reduced_motion());
    let mut presence = presence_cell.get();
    let Some((generation, delay)) = presence.begin_exit(reduced_motion) else {
        return;
    };
    presence_cell.set(presence);

    if delay.is_zero() {
        hide_now(window);
        return;
    }

    if let Some(toast) = window.borrow().as_ref() {
        toast.set_revealed(false);
    }
    let window = window.clone();
    let presence_cell = presence_cell.clone();
    exit_timer.start(TimerMode::SingleShot, delay, move || {
        let mut presence = presence_cell.get();
        if presence.finish_exit(generation) {
            presence_cell.set(presence);
            hide_now(&window);
        }
    });
}

fn hide_now(window: &RefCell<Option<ui::ToastWindow>>) {
    if let Some(window) = window.take() {
        window.set_revealed(false);
        if let Err(error) = window.hide() {
            eprintln!("Failed to hide the toast: {error}");
        }
    }
}

#[cfg(all(test, feature = "testing"))]
mod tests {
    use super::*;
    use crate::{
        Appearance, AppearanceMode,
        motion::{POPUP_ENTER_DURATION, POPUP_EXIT_DURATION},
        testing::{Snapshot, install_headless_platform},
    };

    fn settle_enter(clock: &Cell<Duration>) {
        // Fire the zero-delay reveal trigger, then advance past the entrance animation.
        slint::platform::update_timers_and_animations();
        clock.set(clock.get() + POPUP_ENTER_DURATION + Duration::from_millis(20));
        slint::platform::update_timers_and_animations();
    }

    fn toast_shows(theme: &WindowTheme, name: &str, clock: &Cell<Duration>) {
        let toast = Toast::new("Toast");
        let content = |label: &str, detail: &str, failed| ToastContent {
            icon: MenuIcon::NetworkPing,
            label: label.into(),
            detail: detail.into(),
            failed,
        };
        let place = ToastPlace {
            work_area: Rect {
                x: 0,
                y: 0,
                width: 1920,
                height: 1080,
            },
            scale: 1.5,
        };
        let shot = |file: &str| {
            let window = toast.window();
            let size = (window.get_toast_width(), window.get_toast_height());
            let snapshot = Snapshot::take(window.window(), size, place.scale);
            snapshot.assert_corners_transparent();
            // The last glyphs are inside the pill, left of its end padding.
            let background = snapshot.at(12.0, 28.0);
            assert!(snapshot.marks((size.0 - 60.0, size.0 - 22.0), (14.0, 42.0), background) > 20);
            assert_eq!(
                snapshot.marks((size.0 - 20.0, size.0 - 12.0), (24.0, 32.0), background),
                0
            );
            snapshot.save(&format!("{file}-{name}"));
            size.0
        };

        toast
            .show(theme, &content("系统代理", "已启用", false), place)
            .unwrap();
        assert!(
            !toast.window().get_revealed(),
            "toast starts hidden before reveal tick"
        );
        settle_enter(clock);
        assert!(
            toast.window().get_revealed(),
            "toast reveals after enter tick"
        );
        let short = shot("toast");
        clock.set(clock.get() + TOAST_DURATION / 2);
        slint::platform::update_timers_and_animations();
        // The next one takes its place, resizes it and gets its full time.
        toast
            .show(theme, &content(&"长".repeat(60), "", true), place)
            .unwrap();
        assert!(shot("toast-failed") > short);
        assert_eq!(toast.window().get_toast_width(), 420.0);
        clock.set(clock.get() + TOAST_DURATION / 2);
        slint::platform::update_timers_and_animations();
        assert!(toast.is_shown());
        clock.set(clock.get() + TOAST_DURATION);
        slint::platform::update_timers_and_animations();
        assert!(!toast.is_shown());
        // Let the exit fade finish and verify the OS window is released.
        clock.set(clock.get() + POPUP_EXIT_DURATION + Duration::from_millis(20));
        slint::platform::update_timers_and_animations();
        assert!(toast.window.borrow().is_none());
    }

    #[test]
    fn a_toast_fits_its_text_and_leaves() {
        let clock = install_headless_platform();
        for (mode, name) in [
            (AppearanceMode::Light, "light"),
            (AppearanceMode::Dark, "dark"),
        ] {
            let theme = WindowTheme::new(&Appearance {
                mode,
                ..Default::default()
            });
            toast_shows(&theme, name, &clock);
        }
    }
}
