//! What the controls do for the pointer, the keys and a screen reader.

use std::{cell::RefCell, rc::Rc};

use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use nyanpasu_material::AppearanceMode;
use nyanpasu_material_compare::{Stage, bounds, ui};
use slint::{ComponentHandle as _, platform::Key};

const SWITCH: (f32, f32) = (68.0, 48.0);
const SLIDER: (f32, f32) = (316.0, 64.0);

fn stage(specimen: &str, size: (f32, f32)) -> Stage {
    Stage::new(specimen, size, AppearanceMode::Light)
}

/// What the slider reported: `c` for `changed` and `r` for `released`.
fn slider_log(stage: &Stage) -> Rc<RefCell<String>> {
    let log = Rc::<RefCell<String>>::default();
    let (changed, released) = (log.clone(), log.clone());
    stage
        .window
        .on_changed(move |value| *changed.borrow_mut() += &format!("c{value} "));
    stage
        .window
        .on_released(move |value| *released.borrow_mut() += &format!("r{value} "));
    log
}

#[test]
fn a_switch_answers_to_pointer_keys_and_screen_reader() {
    let stage = stage("switch-off", SWITCH);
    let toggles = Rc::new(RefCell::new(0));
    let counter = toggles.clone();
    stage.window.on_toggled(move || *counter.borrow_mut() += 1);
    let switch = stage.component();
    assert_eq!(switch.accessible_role(), Some(AccessibleRole::Switch));
    assert_eq!(switch.accessible_label().as_deref(), Some("Switch"));
    assert_eq!(switch.accessible_checkable(), Some(true));

    let mut on = false;
    let mut toggled = |what: &str| {
        on = !on;
        assert_eq!(switch.accessible_checked(), Some(on), "{what}");
    };
    stage.press(34.0, 24.0);
    stage.release(34.0, 24.0);
    toggled("a click");
    stage.key(" ");
    toggled("the space bar");
    stage.key(Key::Return);
    toggled("the return key");
    switch.invoke_accessible_default_action();
    toggled("a screen reader");
    assert_eq!(*toggles.borrow(), 4);

    stage.window.set_enabled(false);
    stage.press(34.0, 24.0);
    stage.release(34.0, 24.0);
    stage.key(" ");
    switch.invoke_accessible_default_action();
    assert_eq!(switch.accessible_enabled(), Some(false));
    assert_eq!(*toggles.borrow(), 4, "a disabled switch stays");
}

#[test]
fn a_switch_item_is_named_and_toggles_only_at_its_switch() {
    let stage = stage("switch-item", (316.0, 80.0));
    let switch = stage.part("Switch::track").unwrap();
    let [x, y, width, height] = bounds(&switch);
    let control = stage.part("SwitchItem::control").unwrap();
    assert_eq!(control.accessible_label().as_deref(), Some("System proxy"));
    stage.press(60.0, 40.0);
    stage.release(60.0, 40.0);
    assert_eq!(control.accessible_checked(), Some(false), "its name");
    stage.press(x + width / 2.0, y + height / 2.0);
    stage.release(x + width / 2.0, y + height / 2.0);
    assert_eq!(control.accessible_checked(), Some(true), "its switch");
}

#[test]
fn only_the_keyboard_shows_the_focus_ring() {
    for (specimen, size) in [("switch-on", SWITCH), ("slider-medium", SLIDER)] {
        let stage = stage(specimen, size);
        let plain = stage.shot(1.0).at(size.0 / 2.0, 5.0);
        stage.press(size.0 / 2.0, 24.0);
        stage.release(size.0 / 2.0, 24.0);
        stage.settle();
        assert_eq!(stage.shot(1.0).at(size.0 / 2.0, 5.0), plain, "{specimen}");

        let stage = self::stage(specimen, size);
        stage.tab();
        stage.settle();
        assert_ne!(stage.shot(1.0).at(size.0 / 2.0, 5.0), plain, "{specimen}");
        stage.window.set_enabled(false);
        stage.settle();
        assert_eq!(stage.shot(1.0).at(size.0 / 2.0, 5.0), plain, "{specimen}");
    }
}

#[test]
fn a_drag_moves_the_slider_and_ends_once() {
    let stage = stage("slider-medium", SLIDER);
    let log = slider_log(&stage);
    // Off the center of the handle, which must not jump.
    stage.press(140.0, 32.0);
    assert_eq!(*log.borrow(), "");
    stage.move_to(140.0 + 25.2, 32.0);
    stage.move_to(140.0 + 50.4, 60.0);
    stage.release(140.0 + 50.4, 60.0);
    assert_eq!(*log.borrow(), "c50 c60 r60 ");

    log.borrow_mut().clear();
    stage.move_to(20.0, 32.0);
    assert_eq!(*log.borrow(), "", "the pointer let go");
    // On the track the handle goes to the pointer.
    stage.press(8.0 + 24.0 + 25.2, 32.0);
    stage.move_to(-50.0, 32.0);
    stage.release(-50.0, 32.0);
    assert_eq!(*log.borrow(), "c10 c0 r0 ");
}

#[test]
fn a_slider_answers_to_keys_and_screen_reader() {
    let stage = stage("slider-medium", SLIDER);
    let log = slider_log(&stage);
    stage.tab();
    for (key, expected) in [
        (Key::RightArrow, "c41 r41 "),
        (Key::UpArrow, "c42 r42 "),
        (Key::LeftArrow, "c41 r41 "),
        (Key::DownArrow, "c40 r40 "),
        (Key::PageUp, "c50 r50 "),
        (Key::PageDown, "c40 r40 "),
        (Key::End, "c100 r100 "),
        (Key::RightArrow, ""),
        (Key::Home, "c0 r0 "),
    ] {
        stage.key(key);
        assert_eq!(log.take(), expected);
    }
    stage.key_down(Key::RightArrow);
    stage.key_down(Key::RightArrow);
    stage.key_up(Key::RightArrow);
    assert_eq!(log.take(), "c1 c2 r2 ", "a key that repeats ends once");

    let slider = stage.component();
    assert_eq!(slider.accessible_role(), Some(AccessibleRole::Slider));
    assert_eq!(slider.accessible_label().as_deref(), Some("Slider"));
    assert_eq!(slider.accessible_value_minimum(), Some(0.0));
    assert_eq!(slider.accessible_value_maximum(), Some(100.0));
    assert_eq!(slider.accessible_value_step(), Some(1.0));
    slider.invoke_accessible_increment_action();
    slider.invoke_accessible_decrement_action();
    slider.set_accessible_value("73.4");
    assert_eq!(slider.accessible_value().as_deref(), Some("73"));
    assert_eq!(log.take(), "c3 r3 c2 r2 c73 r73 ");

    stage.window.set_enabled(false);
    stage.press(200.0, 32.0);
    stage.release(200.0, 32.0);
    stage.key(Key::Home);
    slider.invoke_accessible_increment_action();
    assert_eq!(log.take(), "", "a disabled slider stays");
}

#[test]
fn less_motion_means_none() {
    let stage = stage("switch-off", SWITCH);
    stage.window.global::<ui::Theme>().set_reduced_motion(true);
    stage.key(Key::Tab);
    stage.key(" ");
    stage.shot(1.0);
    stage.advance(1);
    assert_eq!(bounds(&stage.part("Switch::thumb").unwrap())[0], 32.0);
}

#[test]
fn a_progress_tells_its_value() {
    for (specimen, value) in [
        ("linear-progress-small", "60"),
        ("linear-progress-early", ""),
        ("circular-progress", "60"),
        ("circular-progress-early", ""),
    ] {
        let stage = stage(specimen, (216.0, 64.0));
        let progress = ElementHandle::find_by_accessible_label(&stage.window, "Progress")
            .next()
            .unwrap();
        let role = progress.accessible_role();
        assert_eq!(role, Some(AccessibleRole::ProgressIndicator), "{specimen}");
        assert_eq!(progress.accessible_value().as_deref(), Some(value));
        assert_eq!(progress.accessible_value_maximum(), Some(100.0));
    }
}
