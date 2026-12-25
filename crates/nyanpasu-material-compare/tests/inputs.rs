//! What the fields and the choices do for the pointer, the keys and a screen
//! reader.

use std::{cell::RefCell, rc::Rc};

use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use nyanpasu_material::AppearanceMode;
use nyanpasu_material_compare::{Stage, bounds};
use slint::platform::Key;

fn stage(specimen: &str, size: (f32, f32)) -> Stage {
    Stage::new(specimen, size, AppearanceMode::Light)
}

/// What the window was told, in order: a number, a text in quotes, "toggled" or
/// "opened".
fn events(stage: &Stage) -> Rc<RefCell<Vec<String>>> {
    let events = Rc::<RefCell<Vec<String>>>::default();
    let window = &stage.window;
    let list = events.clone();
    window.on_changed(move |value| list.borrow_mut().push(value.to_string()));
    let list = events.clone();
    window.on_written(move |text| list.borrow_mut().push(format!("{text:?}")));
    let list = events.clone();
    window.on_toggled(move || list.borrow_mut().push("toggled".into()));
    let list = events.clone();
    window.on_opened(move || list.borrow_mut().push("opened".into()));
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

fn write(stage: &Stage, text: &str) {
    for letter in text.chars() {
        stage.key(letter);
    }
}

fn value(stage: &Stage, label: &str) -> String {
    // Handlers of changed properties run with the next frame.
    stage.advance(0);
    labelled(stage, label)
        .accessible_value()
        .expect("it has a value")
        .into()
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

#[test]
fn text_is_written_into_an_input() {
    let stage = stage("input", (256.0, 80.0));
    let events = events(&stage);
    let input = labelled(&stage, "Apply");
    assert_eq!(input.accessible_role(), Some(AccessibleRole::TextInput));
    assert_eq!(input.accessible_placeholder_text().as_deref(), Some("Core"));
    // On the label, which is where the text will be.
    stage.press(30.0, 44.0);
    stage.release(30.0, 44.0);
    write(&stage, "日a");
    stage.key(Key::Return);
    assert_eq!(events.take(), ["\"日\"", "\"日a\"", "opened"]);
    assert_eq!(value(&stage, "Apply"), "日a");
    input.set_accessible_value("b");
    assert_eq!(events.take(), ["\"b\""]);

    stage.window.set_enabled(false);
    write(&stage, "c");
    input.set_accessible_value("d");
    assert_eq!(value(&stage, "Apply"), "b");
    assert_eq!(events.take(), [""; 0]);
}

#[test]
fn a_long_text_follows_the_cursor() {
    let stage = stage("long-input", (156.0, 80.0));
    // It has nothing but its text: the same picture means the same place.
    let start = stage.shot(1.0);
    let background = start.at(20.0, 20.0);
    let ink = |from: f32, to: f32| stage.shot(1.0).marks((from, to), (24.0, 48.0), background);
    stage.press(20.0, 36.0);
    stage.release(20.0, 36.0);
    stage.key(Key::End);
    stage.settle();
    assert!(ink(110.0, 132.0) > 0, "the end is in sight");
    assert_eq!(
        ink(11.0, 23.0) + ink(134.0, 145.0),
        0,
        "the margins are free"
    );
    let end = ink(24.0, 132.0);
    stage.key(Key::Home);
    stage.leave();
    stage.settle();
    assert_ne!(ink(24.0, 132.0), end);
    let first = start.marks((24.0, 132.0), (24.0, 48.0), background);
    assert_eq!(ink(24.0, 132.0), first, "back at the start");
}

#[test]
fn a_password_is_only_shown_on_demand() {
    let stage = stage("password-input", (256.0, 80.0));
    assert_eq!(value(&stage, "Apply"), "", "not even to a screen reader");
    let toggle = labelled(&stage, "Show password");
    assert_eq!(toggle.accessible_checked(), Some(false));
    click(&stage, &toggle);
    assert_eq!(toggle.accessible_checked(), Some(true));
    assert_eq!(value(&stage, "Apply"), "Core");
    stage.key(Key::Tab);
    stage.key(Key::Tab);
    stage.key(" ");
    assert_eq!(value(&stage, "Apply"), "");
}

#[test]
fn a_numeric_input_keeps_to_numbers_and_its_limits() {
    let stage = stage("numeric-input", (256.0, 80.0));
    let events = events(&stage);
    click(&stage, &labelled(&stage, "Port"));
    stage.key(Key::End);
    write(&stage, "x");
    assert_eq!(value(&stage, "Port"), "7890");
    // Too much, but the user may still want to change another digit.
    write(&stage, "1");
    assert_eq!(value(&stage, "Port"), "78901");
    assert_eq!(events.take(), ["65535"]);
    stage.leave();
    assert_eq!(value(&stage, "Port"), "65535");

    stage.enter();
    stage.key(Key::End);
    for _ in 0..5 {
        stage.key(Key::Backspace);
    }
    assert_eq!(value(&stage, "Port"), "");
    assert_eq!(events.take(), ["6553", "655", "65", "6", "6"]);
    write(&stage, "-");
    assert_eq!(value(&stage, "Port"), "-");
    stage.leave();
    assert_eq!(value(&stage, "Port"), "", "that is no number");
}

#[test]
fn tab_does_not_select_what_is_in_a_text_area() {
    let stage = stage("textarea-value", (256.0, 126.0));
    let events = events(&stage);
    stage.tab();
    stage.settle();
    stage.key(Key::Return);
    write(&stage, "a");
    let text = value(&stage, "Apply");
    assert!(text.contains("Core") && text.contains("Small"), "{text}");
    assert_eq!(text.lines().count(), 3);
    assert_eq!(events.borrow().len(), 2);
}

#[test]
fn a_search_is_cleared() {
    let stage = stage("search-field-value", (256.0, 56.0));
    let events = events(&stage);
    click(&stage, &labelled(&stage, "Clear"));
    assert_eq!(value(&stage, "Search"), "");
    let clear = || {
        ElementHandle::find_by_accessible_label(&stage.window, "Clear")
            .next()
            .is_some()
    };
    assert!(!clear(), "there is nothing left to clear");
    write(&stage, "a");
    assert_eq!(events.take(), ["\"\"", "\"a\""], "it still has the focus");
    assert!(clear());
    stage.key(Key::Escape);
    assert_eq!(events.take(), ["\"\""]);
    stage.key(Key::Escape);
    assert_eq!(events.take(), [""; 0]);

    write(&stage, "b");
    stage.window.set_enabled(false);
    assert!(!clear());
}

#[test]
fn a_stepper_counts() {
    let stage = stage("stepper-limits", (256.0, 80.0));
    let events = events(&stage);
    let stepper = labelled(&stage, "Core");
    assert_eq!(stepper.accessible_role(), Some(AccessibleRole::Spinbox));
    let more = labelled(&stage, "Increase");
    let less = labelled(&stage, "Decrease");
    click(&stage, &more);
    click(&stage, &more);
    assert_eq!(more.accessible_enabled(), Some(false), "at the maximum");
    click(&stage, &more);
    assert_eq!(events.take(), ["1", "2"]);
    stepper.invoke_accessible_decrement_action();
    assert_eq!(events.take(), ["1"]);

    let [x, y, width, ..] = bounds(&stepper);
    stage.press(x + width / 2.0, y + 44.0);
    stage.release(x + width / 2.0, y + 44.0);
    stage.key(Key::DownArrow);
    stage.key(Key::Home);
    assert_eq!(less.accessible_enabled(), Some(false), "at the minimum");
    stage.key(Key::End);
    stage.key(Key::UpArrow);
    assert_eq!(events.take(), ["0", "-1", "2"]);

    stage.key(Key::Backspace);
    write(&stage, "9");
    assert_eq!(events.take(), [""; 0], "not yet");
    assert_eq!(more.accessible_enabled(), Some(false), "9 is more than 2");
    stage.key(Key::Return);
    assert_eq!(value(&stage, "Core"), "2");
    stage.key(Key::Backspace);
    write(&stage, "0");
    stage.key(Key::Tab);
    assert_eq!(value(&stage, "Core"), "0");
    assert_eq!(events.take(), ["0"]);
}

#[test]
fn a_text_that_is_no_number_leaves_a_stepper_alone() {
    let stage = stage("stepper-limits", (256.0, 80.0));
    let events = events(&stage);
    let before = stage.shot(1.0);
    stage.press(128.0, 52.0);
    stage.release(128.0, 52.0);
    write(&stage, "x");
    assert_ne!(
        stage.shot(1.0).pixels().as_bytes(),
        before.pixels().as_bytes()
    );
    // The button to increase it, and out.
    stage.key(Key::Tab);
    stage.key(Key::Tab);
    stage.settle();
    assert_eq!(value(&stage, "Core"), "0");
    assert_eq!(events.take(), [""; 0]);
}

#[test]
fn an_error_makes_room_for_itself() {
    let stage = stage("field-error", (256.0, 200.0));
    let height = || stage.part("Field::root").unwrap().size().height;
    assert_eq!(height(), 20.0 + 6.0 + 36.0);
    stage.window.set_text("Sort".into());
    stage.shot(1.0);
    stage.advance(100);
    stage.shot(1.0);
    let half = height();
    stage.settle();
    assert_eq!(height(), 20.0 + 6.0 + 36.0 + 6.0 + 16.0);
    assert!(half < height());
    labelled(&stage, "Sort");
    stage.window.set_text("".into());
    stage.settle();
    assert_eq!(height(), 20.0 + 6.0 + 36.0);
}
