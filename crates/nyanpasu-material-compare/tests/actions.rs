//! What the buttons do for the pointer, the keys and a screen reader.

use std::{cell::Cell, rc::Rc};

use i_slint_backend_testing::AccessibleRole;
use nyanpasu_material::AppearanceMode;
use nyanpasu_material_compare::{Stage, ui};
use slint::{
    ComponentHandle as _,
    platform::{Key, WindowEvent},
};

const BUTTON: (f32, f32) = (104.0, 72.0);

fn stage(specimen: &str, size: (f32, f32)) -> Stage {
    Stage::new(specimen, size, AppearanceMode::Light)
}

fn clicks(stage: &Stage) -> Rc<Cell<u32>> {
    let clicks = Rc::<Cell<u32>>::default();
    let counter = clicks.clone();
    stage
        .window
        .on_toggled(move || counter.set(counter.get() + 1));
    clicks
}

#[test]
fn a_button_answers_to_pointer_keys_and_screen_reader() {
    for (specimen, size, middle) in [
        ("button-flat", BUTTON, 28.0),
        ("icon-button", (52.0, 52.0), 26.0),
    ] {
        let stage = stage(specimen, size);
        let clicks = clicks(&stage);
        let button = stage.component();
        assert_eq!(button.accessible_role(), Some(AccessibleRole::Button));
        assert_eq!(button.accessible_label().as_deref(), Some("Save"));
        let all = || {
            stage.press(middle, middle);
            stage.release(middle, middle);
            stage.key(" ");
            stage.key_down(Key::Return);
            let text = Key::Return.into();
            let repeated = WindowEvent::KeyPressRepeated { text };
            stage.window.window().dispatch_event(repeated);
            stage.key_up(Key::Return);
            button.invoke_accessible_default_action();
            clicks.take()
        };
        assert_eq!(all(), 4, "{specimen}: a key that repeats clicks once");
        stage.window.set_enabled(false);
        assert_eq!(all(), 0, "{specimen} is disabled");
        assert_eq!(button.accessible_enabled(), Some(false));
    }
}

#[test]
fn a_checkable_button_stays_down() {
    let stage = stage("button-checked", BUTTON);
    let button = stage.component();
    assert_eq!(button.accessible_checkable(), Some(true));
    assert_eq!(button.accessible_checked(), Some(true));
    // The corner is square while it is down, and round while it is not.
    let corner = |stage: &Stage| {
        stage.settle();
        stage.shot(1.0).at(12.0, 12.0)
    };
    let checked = corner(&stage);
    stage.press(48.0, 36.0);
    stage.release(48.0, 36.0);
    stage.move_to(0.0, 0.0);
    assert_eq!(button.accessible_checked(), Some(false));
    assert_ne!(corner(&stage), checked);

    let stage = self::stage("button-flat", BUTTON);
    assert_eq!(stage.component().accessible_checkable(), Some(false));
}

#[test]
fn a_press_shows_without_the_ripple() {
    let stage = stage("button-basic", BUTTON);
    stage.window.global::<ui::Theme>().set_ripple(false);
    stage.move_to(30.0, 14.0);
    stage.settle();
    let hovered = stage.shot(1.0).at(30.0, 14.0);
    stage.press(30.0, 14.0);
    stage.settle();
    assert_ne!(stage.shot(1.0).at(30.0, 14.0), hovered);
    stage.release(30.0, 14.0);
    stage.settle();
    assert_eq!(stage.shot(1.0).at(30.0, 14.0), hovered);
}
