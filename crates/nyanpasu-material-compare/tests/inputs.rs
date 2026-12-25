//! What the fields to fill in do for the pointer, the keys and a screen reader.

use std::{cell::RefCell, rc::Rc};

use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use nyanpasu_material::AppearanceMode;
use nyanpasu_material_compare::{Stage, bounds};
use slint::platform::Key;

fn stage(specimen: &str, size: (f32, f32)) -> Stage {
    Stage::new(specimen, size, AppearanceMode::Light)
}

/// What the window was told, in order: an index or "toggled".
fn events(stage: &Stage) -> Rc<RefCell<Vec<String>>> {
    let events = Rc::<RefCell<Vec<String>>>::default();
    let window = &stage.window;
    let list = events.clone();
    window.on_changed(move |value| list.borrow_mut().push(value.to_string()));
    let list = events.clone();
    window.on_toggled(move || list.borrow_mut().push("toggled".into()));
    events
}

fn labelled(stage: &Stage, label: &str) -> ElementHandle {
    ElementHandle::find_by_accessible_label(&stage.window, label)
        .next()
        .unwrap_or_else(|| panic!("something is called {label}"))
}

fn click(stage: &Stage, element: &ElementHandle) {
    let [x, y, width, height] = bounds(element);
    stage.press(x + width / 2.0, y + height / 2.0);
    stage.release(x + width / 2.0, y + height / 2.0);
}

#[test]
fn a_checkbox_is_toggled_with_a_click_and_with_space() {
    let stage = stage("checkbox-text", (100.0, 36.0));
    let events = events(&stage);
    let checkbox = labelled(&stage, "Apply");
    assert_eq!(checkbox.accessible_role(), Some(AccessibleRole::Checkbox));
    assert_eq!(checkbox.accessible_checked(), Some(true));
    // On its text.
    stage.press(60.0, 18.0);
    stage.release(60.0, 18.0);
    assert_eq!(checkbox.accessible_checked(), Some(false));
    stage.key(" ");
    assert_eq!(checkbox.accessible_checked(), Some(true));
    // In a dialog that is for its button.
    stage.key(Key::Return);
    checkbox.invoke_accessible_default_action();
    assert_eq!(events.take(), ["toggled"; 3]);

    stage.window.set_enabled(false);
    click(&stage, &checkbox);
    stage.key(" ");
    checkbox.invoke_accessible_default_action();
    assert_eq!(events.take(), [""; 0]);
}

#[test]
fn the_arrows_pick_a_radio_option() {
    for (specimen, size, first) in [
        ("radio-group", (120.0, 152.0), "2"),
        ("radio-group-horizontal", (280.0, 56.0), "2"),
        ("radio-group-cards", (276.0, 200.0), "1"),
    ] {
        let stage = stage(specimen, size);
        let events = events(&stage);
        stage.tab();
        // On the first option if none is on.
        stage.key(Key::DownArrow);
        stage.settle();
        assert_eq!(events.take(), [first], "{specimen}");
        click(&stage, &labelled(&stage, "Apply"));
        let apply = labelled(&stage, "Apply");
        assert_eq!(apply.accessible_role(), Some(AccessibleRole::RadioButton));
        assert_eq!(apply.accessible_checked(), Some(true));
        // Goes around the end.
        stage.key(Key::LeftArrow);
        stage.settle();
        assert_eq!(events.take(), ["0", "2"], "{specimen}");
        stage.key(" ");
        assert_eq!(events.take(), [""; 0], "{specimen}: it is on already");

        stage.window.set_enabled(false);
        stage.key(Key::DownArrow);
        click(&stage, &labelled(&stage, "Apply"));
        labelled(&stage, "Run").invoke_accessible_default_action();
        assert_eq!(events.take(), [""; 0], "{specimen} is disabled");
    }
}

#[test]
fn space_picks_the_radio_option_that_tab_goes_to() {
    let stage = stage("radio-group-cards", (276.0, 200.0));
    let events = events(&stage);
    stage.tab();
    stage.key(" ");
    assert_eq!(events.take(), ["0"]);
}

#[test]
fn the_arrows_pass_disabled_radio_options() {
    let stage = stage("radio-group-gap", (120.0, 152.0));
    let events = events(&stage);
    stage.tab();
    stage.key(Key::DownArrow);
    stage.settle();
    assert_eq!(events.take(), ["2"]);
    // Only the first is left.
    stage.key(Key::UpArrow);
    stage.settle();
    stage.window.set_enabled(false);
    stage.settle();
    assert_eq!(events.take(), ["0"]);
    stage.key(Key::DownArrow);
    stage.settle();
    assert_eq!(events.take(), [""; 0]);
}

#[test]
fn tab_finds_the_first_usable_option_of_a_group_that_was_disabled() {
    let stage = stage("late-radio-group", (120.0, 152.0));
    let events = events(&stage);
    stage.window.set_late(true);
    stage.settle();
    stage.tab();
    stage.key(" ");
    assert_eq!(events.take(), ["1"]);
}
