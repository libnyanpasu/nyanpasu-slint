//! Shows the specimens of `compare/specimens.json` without an OS window, for
//! the tests of this crate.

use std::{cell::Cell, path::PathBuf, rc::Rc, time::Duration};

use i_slint_backend_testing::{ElementHandle, ElementQuery};
use nyanpasu_color::Argb;
use nyanpasu_material::{
    Appearance, AppearanceMode, WindowTheme, apply_theme,
    testing::{Snapshot, install_headless_platform},
};
use nyanpasu_theme::ThemeOptions;
use slint::{
    ComponentHandle as _, LogicalPosition, LogicalSize, SharedString,
    platform::{Key, PointerEventButton, WindowEvent},
};

/// The components, compiled with the names of their elements.
#[allow(clippy::all, clippy::pedantic)]
pub mod ui {
    slint::include_modules!();
}

/// The color that `theme.css` of the web is made from.
const SOURCE: Argb = Argb::from_rgb(0x3e, 0x64, 0xa7);

/// A file of the `compare` directory.
#[must_use]
pub fn compare_file(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../compare")
        .join(name)
}

/// The theme that the web's pictures are taken in.
#[must_use]
pub fn theme(mode: AppearanceMode) -> WindowTheme {
    WindowTheme::new(&Appearance {
        options: ThemeOptions {
            source: Some(SOURCE),
            ..Default::default()
        },
        mode,
    })
}

/// One specimen in a window of its own.
pub struct Stage {
    pub window: ui::Specimens,
    clock: Rc<Cell<Duration>>,
    size: (f32, f32),
}

impl Stage {
    /// # Panics
    ///
    /// If the window cannot be made.
    #[must_use]
    pub fn new(specimen: &str, size: (f32, f32), mode: AppearanceMode) -> Self {
        let clock = install_headless_platform();
        let window = ui::Specimens::new().expect("the window is made");
        apply_theme!(&window, ui, &theme(mode));
        window.set_specimen(specimen.into());
        window.window().set_size(LogicalSize::new(size.0, size.1));
        let stage = Self {
            window,
            clock,
            size,
        };
        // What is drawn first does not animate.
        stage.shot(1.0);
        stage
    }

    #[allow(clippy::must_use_candidate, reason = "drawing starts animations")]
    pub fn shot(&self, scale: f32) -> Snapshot {
        Snapshot::take(self.window.window(), self.size, scale)
    }

    pub fn advance(&self, millis: u64) {
        self.clock
            .set(self.clock.get() + Duration::from_millis(millis));
        slint::platform::update_timers_and_animations();
    }

    /// Waits for every animation to end.
    pub fn settle(&self) {
        // Drawing reads the properties, which is what starts an animation.
        self.shot(1.0);
        self.advance(5000);
    }

    /// Goes on to a moment that is `millis` after the start of every animation
    /// that repeats.
    pub fn loop_at(&self, millis: u64) {
        /// The periods 900, 1000, 1400, 2000, 2100 and 5332 ms all divide it.
        const COMMON_PERIOD: u128 = 167_958_000;
        let past = self.clock.get().as_millis() / COMMON_PERIOD;
        let start =
            u64::try_from((past + 1) * COMMON_PERIOD).expect("the clock is far from its end");
        self.clock.set(Duration::from_millis(start + millis));
        slint::platform::update_timers_and_animations();
    }

    fn send(&self, event: WindowEvent) {
        self.window.window().dispatch_event(event);
    }

    pub fn move_to(&self, x: f32, y: f32) {
        self.send(WindowEvent::PointerMoved {
            position: LogicalPosition::new(x, y),
        });
    }

    pub fn press(&self, x: f32, y: f32) {
        self.move_to(x, y);
        self.send(WindowEvent::PointerPressed {
            position: LogicalPosition::new(x, y),
            button: PointerEventButton::Left,
        });
    }

    pub fn release(&self, x: f32, y: f32) {
        self.send(WindowEvent::PointerReleased {
            position: LogicalPosition::new(x, y),
            button: PointerEventButton::Left,
        });
    }

    /// Turns the wheel sideways above a point.
    pub fn wheel(&self, x: f32, y: f32, delta_x: f32) {
        self.send(WindowEvent::PointerScrolled {
            position: LogicalPosition::new(x, y),
            delta_x,
            delta_y: 0.0,
        });
    }

    /// Turns the wheel above a point. What is below comes up with less than 0.
    pub fn scroll(&self, x: f32, y: f32, delta_y: f32) {
        self.send(WindowEvent::PointerScrolled {
            position: LogicalPosition::new(x, y),
            delta_x: 0.0,
            delta_y,
        });
    }

    pub fn key_down(&self, key: impl Into<SharedString>) {
        self.send(WindowEvent::KeyPressed { text: key.into() });
    }

    pub fn key_up(&self, key: impl Into<SharedString>) {
        self.send(WindowEvent::KeyReleased { text: key.into() });
    }

    pub fn key(&self, key: impl Into<SharedString>) {
        let key = key.into();
        self.key_down(key.clone());
        self.key_up(key);
    }

    /// Moves the focus to the component, like a user at the keyboard.
    pub fn tab(&self) {
        self.key(Key::Tab);
    }

    /// Takes the focus away, as another window does.
    pub fn leave(&self) {
        self.send(WindowEvent::WindowActiveChanged(false));
        self.advance(0);
    }

    /// Gives it back.
    pub fn enter(&self) {
        self.send(WindowEvent::WindowActiveChanged(true));
        self.advance(0);
    }

    /// The root of the component under test.
    ///
    /// # Panics
    ///
    /// If there is no specimen with that name.
    #[must_use]
    pub fn component(&self) -> ElementHandle {
        ElementQuery::from_root(&self.window)
            .match_descendants()
            .find_first()
            .expect("the specimen exists")
    }

    /// The element `name` of the component `Component`, as `Component::name`.
    #[must_use]
    pub fn part(&self, name: &str) -> Option<ElementHandle> {
        ElementHandle::find_by_element_id(&self.window, name).next()
    }
}

/// `x`, `y`, width and height in the canvas.
#[must_use]
pub fn bounds(element: &ElementHandle) -> [f32; 4] {
    let (position, size) = (element.absolute_position(), element.size());
    [position.x, position.y, size.width, size.height]
}
