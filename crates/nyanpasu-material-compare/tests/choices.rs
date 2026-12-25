//! What the groups, the chips and the other small controls do for the pointer,
//! the keys, a screen reader and over time.

use std::{cell::RefCell, rc::Rc};

use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use nyanpasu_material::AppearanceMode;
use nyanpasu_material_compare::{Stage, bounds, ui};
use slint::{ComponentHandle as _, platform::Key};

fn stage(specimen: &str, size: (f32, f32)) -> Stage {
    Stage::new(specimen, size, AppearanceMode::Light)
}

/// What the window was told, in order: an index, "toggled" or "opened".
fn events(stage: &Stage) -> Rc<RefCell<Vec<String>>> {
    let events = Rc::<RefCell<Vec<String>>>::default();
    let window = &stage.window;
    let list = events.clone();
    window.on_changed(move |index| list.borrow_mut().push(index.to_string()));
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

const GROUPS: [(&str, (f32, f32)); 4] = [
    ("button-group", (236.0, 56.0)),
    ("segmented-button", (316.0, 60.0)),
    ("segmented-button-tabs", (316.0, 60.0)),
    ("segmented-button-glass", (240.0, 52.0)),
];

#[test]
fn a_choice_moves_with_the_arrows_and_is_made_with_space() {
    for (specimen, size) in GROUPS {
        let stage = stage(specimen, size);
        let events = events(&stage);
        let on = || {
            ["Apply", "Run", "Sort"]
                .map(|name| labelled(&stage, name).accessible_checked() == Some(true))
        };
        let run = labelled(&stage, "Run");
        assert_eq!(run.accessible_role(), Some(AccessibleRole::RadioButton));
        assert_eq!(on(), [false, true, false], "{specimen}");
        click(&stage, &run);
        assert_eq!(events.take(), [""; 0], "{specimen}: it was on already");
        click(&stage, &labelled(&stage, "Apply"));
        assert_eq!(on(), [true, false, false], "{specimen}");
        // Goes around the end.
        stage.key(Key::LeftArrow);
        assert_eq!(on(), [true, false, false], "{specimen}: arrows only move");
        stage.key(" ");
        assert_eq!(on(), [false, false, true], "{specimen}");
        labelled(&stage, "Run").invoke_accessible_default_action();
        assert_eq!(events.take(), ["0", "2", "1"], "{specimen}");

        stage.window.set_enabled(false);
        click(&stage, &labelled(&stage, "Apply"));
        stage.key(" ");
        labelled(&stage, "Apply").invoke_accessible_default_action();
        assert_eq!(events.take(), [""; 0], "{specimen} is disabled");
    }
}

#[test]
fn tab_goes_to_the_choice_that_is_on_and_the_arrows_pass_disabled_ones() {
    for (specimen, size) in GROUPS {
        let stage = stage(specimen, size);
        let events = events(&stage);
        stage.tab();
        stage.key(Key::RightArrow);
        stage.key(Key::Return);
        assert_eq!(events.take(), ["2"], "{specimen} starts at the second");
    }
    for specimen in ["button-group-gap", "segmented-button-gap"] {
        let stage = stage(specimen, (316.0, 60.0));
        let events = events(&stage);
        stage.tab();
        stage.key(Key::RightArrow);
        stage.settle();
        stage.key(" ");
        assert_eq!(events.take(), ["2"], "{specimen}");
        stage.key(Key::LeftArrow);
        stage.settle();
        stage.key(" ");
        assert_eq!(events.take(), ["0"], "{specimen}");
    }
}

#[test]
fn several_choices_can_be_on() {
    let stage = stage("button-group-square", (200.0, 48.0));
    let events = events(&stage);
    let sort = labelled(&stage, "Sort");
    assert_eq!(sort.accessible_role(), Some(AccessibleRole::Button));
    click(&stage, &sort);
    click(&stage, &labelled(&stage, "Run"));
    assert_eq!(events.take(), ["0", "2"]);
    assert_eq!(labelled(&stage, "Sort").accessible_checked(), Some(true));
    assert_eq!(labelled(&stage, "Run").accessible_checked(), Some(false));
}

#[test]
fn the_button_that_is_held_grows_and_the_others_make_room() {
    let size = (300.0, 56.0);
    let widths = |stage: &Stage| {
        stage.settle();
        ["Apply", "Run", "Sort"].map(|name| labelled(stage, name).size().width)
    };
    let stage = stage("standard-button-group", size);
    let events = events(&stage);
    let rest = widths(&stage);
    let [x, y, ..] = bounds(&labelled(&stage, "Run"));
    stage.press(x + 8.0, y + 8.0);
    let held = widths(&stage);
    // What it is on the web, where a text button is never below 64 wide.
    assert_eq!(
        [held[0] - rest[0], held[1] - rest[1], held[2] - rest[2]],
        [-7.0, 10.0, -4.0]
    );
    stage.release(x + 8.0, y + 8.0);
    assert_eq!(widths(&stage), rest);
    assert_eq!(events.take(), ["1"]);
    assert_eq!(labelled(&stage, "Run").accessible_checked(), Some(false));

    stage.key_down(" ");
    assert_eq!(widths(&stage), held, "a key holds it too");
    stage.key_up(" ");
    assert_eq!(widths(&stage), rest);
    stage.window.global::<ui::Theme>().set_reduced_motion(true);
    stage.press(x + 8.0, y + 8.0);
    assert_eq!(widths(&stage), rest, "nothing moves with reduced motion");
}

#[test]
fn a_filter_chip_makes_room_for_its_mark() {
    let stage = stage("filter-chip", (112.0, 48.0));
    let events = events(&stage);
    let chip = labelled(&stage, "Apply");
    let width = chip.size().width;
    click(&stage, &chip);
    stage.settle();
    assert_eq!(chip.accessible_checked(), Some(true));
    assert_eq!(chip.size().width - width, 18.0);
    stage.key(Key::Return);
    chip.invoke_accessible_default_action();
    assert_eq!(events.take(), ["toggled"; 3]);
    stage.window.set_enabled(false);
    click(&stage, &chip);
    stage.key(" ");
    assert_eq!(events.take(), [""; 0]);
}

#[test]
fn an_input_chip_is_removed_by_its_button_or_a_key() {
    let stage = stage("input-chip-both", (128.0, 48.0));
    let events = events(&stage);
    stage.press(20.0, 16.0);
    stage.release(20.0, 16.0);
    stage.key(Key::Backspace);
    stage.key(Key::Delete);
    let remove = labelled(&stage, "Remove");
    click(&stage, &remove);
    remove.invoke_accessible_default_action();
    // The button is the next stop of Tab.
    stage.tab();
    stage.key(" ");
    assert_eq!(
        events.take(),
        ["toggled", "opened", "opened", "opened", "opened", "opened"]
    );

    let stage = self::stage("input-chip", (104.0, 48.0));
    let events = self::events(&stage);
    stage.tab();
    stage.key(Key::Backspace);
    assert_eq!(events.take(), [""; 0], "it cannot be removed");
}
