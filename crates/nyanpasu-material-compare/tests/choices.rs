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
fn tab_finds_the_first_usable_option_of_a_group_that_was_disabled() {
    let stage = stage("late-groups", (320.0, 260.0));
    let events = events(&stage);
    stage.window.set_late(true);
    stage.settle();
    for _ in 0..2 {
        stage.tab();
        stage.key(" ");
        assert_eq!(events.take(), ["1"]);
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

#[test]
fn the_arrows_pass_the_line_of_a_toolbar() {
    for (specimen, size, next, before) in [
        (
            "floating-toolbar",
            (216.0, 104.0),
            Key::RightArrow,
            Key::LeftArrow,
        ),
        (
            "floating-toolbar-vertical",
            (112.0, 208.0),
            Key::DownArrow,
            Key::UpArrow,
        ),
    ] {
        let stage = stage(specimen, size);
        let events = events(&stage);
        stage.tab();
        stage.key(" ");
        assert_eq!(labelled(&stage, "Apply").accessible_checked(), Some(false));
        stage.key(next);
        stage.settle();
        stage.key(" ");
        stage.key(before);
        stage.settle();
        stage.key(" ");
        click(&stage, &labelled(&stage, "Sort"));
        assert_eq!(events.take(), ["0", "2", "0", "3"], "{specimen}");
        // With every tool disabled there is nowhere to go.
        stage.window.set_enabled(false);
        stage.key(next);
        stage.key(" ");
        click(&stage, &labelled(&stage, "Sort"));
        stage.settle();
        assert_eq!(events.take(), [""; 0], "{specimen} is disabled");
    }
}

#[test]
fn a_copy_button_tells_for_a_moment_that_it_copied() {
    let stage = stage("copy-button", (56.0, 56.0));
    let events = events(&stage);
    let label = || stage.component().accessible_label().unwrap();
    stage.window.set_copies(false);
    click(&stage, &stage.component());
    assert_eq!(label(), "Copy to clipboard", "it did not work");
    stage.window.set_copies(true);
    click(&stage, &stage.component());
    assert_eq!(label(), "Copied");
    stage.advance(1000);
    stage.key(" ");
    stage.advance(1000);
    assert_eq!(label(), "Copied", "it starts again");
    stage.advance(600);
    assert_eq!(label(), "Copy to clipboard");
    assert_eq!(events.take(), ["opened"; 3]);
}

#[test]
fn a_notice_closes_with_its_button_or_escape() {
    let stage = stage("notice-card", (376.0, 180.0));
    let events = events(&stage);
    let notice = labelled(&stage, "Update failed");
    click(&stage, &labelled(&stage, "Close"));
    stage.key(Key::Escape);
    click(&stage, &labelled(&stage, "Sort"));
    stage.key(Key::Escape);
    assert_eq!(events.take(), ["opened", "opened", "toggled", "opened"]);
    // Text that does not fit wraps and makes it higher.
    let height = notice.size().height;
    stage
        .window
        .set_text("The network did not answer. ".repeat(4).into());
    stage.settle();
    assert!(notice.size().height > height);
}

#[test]
fn code_keeps_its_lines_and_scrolls_sideways() {
    let stage = stage("code-block", (316.0, 132.0));
    let events = events(&stage);
    click(&stage, &labelled(&stage, "Copy to clipboard"));
    assert_eq!(events.take(), ["opened"]);
    let block = stage.component();
    let height = block.size().height;
    stage.window.set_text("mode: rule ".repeat(9).into());
    stage.settle();
    assert_eq!(block.size().height, height - 20.0, "one line, however long");
    assert_eq!(block.size().width, 300.0);
    let before = stage.shot(1.0);
    stage.wheel(100.0, 70.0, -80.0);
    stage.settle();
    assert!(stage.shot(1.0) != before, "the wheel moves it");
}

#[test]
fn a_text_that_changes_rolls_in() {
    let stage = stage("action-swap-text", (96.0, 40.0));
    let text = stage.component();
    let rest = stage.shot(1.0);
    stage.window.set_text("Sort".into());
    let middle = {
        stage.shot(1.0);
        stage.advance(60);
        stage.shot(1.0)
    };
    assert_eq!(text.accessible_label().as_deref(), Some("Sort"));
    stage.settle();
    assert!(stage.shot(1.0) != middle && middle != rest);

    let window = stage.window.global::<ui::Theme>();
    window.set_reduced_motion(true);
    stage.window.set_text("Apply".into());
    stage.shot(1.0);
    stage.advance(1);
    assert!(stage.shot(1.0) == rest, "it is there at once");
}
