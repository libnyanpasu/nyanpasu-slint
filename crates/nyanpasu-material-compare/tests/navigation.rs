//! What the folding parts and the scrolling do for the pointer, the keys, a
//! screen reader and over time.

use std::{cell::RefCell, rc::Rc};

use i_slint_backend_testing::ElementHandle;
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
    window.on_changed(move |index| list.borrow_mut().push(index.to_string()));
    let list = events.clone();
    window.on_toggled(move || list.borrow_mut().push("toggled".into()));
    events
}

fn labelled(stage: &Stage, label: &str) -> ElementHandle {
    ElementHandle::find_by_accessible_label(&stage.window, label)
        .next()
        .unwrap_or_else(|| panic!("something is called {label}"))
}

fn part(stage: &Stage, name: &str) -> [f32; 4] {
    bounds(
        &stage
            .part(name)
            .unwrap_or_else(|| panic!("there is a {name}")),
    )
}

fn click(stage: &Stage, element: &ElementHandle) {
    let [x, y, width, height] = bounds(element);
    stage.press(x + width / 2.0, y + height / 2.0);
    stage.release(x + width / 2.0, y + height / 2.0);
}

#[track_caller]
fn assert_near(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() < 0.6,
        "{actual} is not {expected}"
    );
}

#[test]
fn an_accordion_has_one_open_section() {
    let stage = stage("accordion", (296.0, 252.0));
    let events = events(&stage);
    let open = || ["Core", "Pause"].map(|name| labelled(&stage, name).accessible_expanded());
    let height = || {
        ["Core", "Pause"].map(|name| {
            let [_, y, _, height] = bounds(&labelled(&stage, name));
            y + height
        })
    };
    assert_eq!(open(), [Some(false), Some(true)]);
    let [_, before] = height();
    click(&stage, &labelled(&stage, "Core"));
    assert_eq!(open(), [Some(true), Some(false)]);
    stage.settle();
    let [_, after] = height();
    assert_near(after - before, 36.0 + 28.0);

    // The focus is on the first, which was clicked.
    stage.tab();
    stage.key(" ");
    assert_eq!(open(), [Some(false), Some(true)]);
    stage.key(Key::Return);
    assert_eq!(open(), [Some(false); 2], "the open one closes");
    labelled(&stage, "Core").invoke_accessible_expand_action();
    assert_eq!(open(), [Some(true), Some(false)]);
    assert_eq!(events.take(), ["toggled"; 4]);

    stage.window.set_enabled(false);
    click(&stage, &labelled(&stage, "Pause"));
    stage.key(" ");
    labelled(&stage, "Pause").invoke_accessible_default_action();
    assert_eq!(events.take(), [""; 0]);
}

#[test]
fn what_is_folded_away_has_no_room_and_no_focus() {
    let stage = stage("fold", (216.0, 260.0));
    let events = events(&stage);
    let after = || bounds(&labelled(&stage, "After"))[1];
    let closed = after();
    assert_near(closed, 8.0 + 36.0);
    stage.tab();
    stage.tab();
    stage.key(" ");
    assert_eq!(events.take(), ["2"], "Tab passes what is not shown");

    let fold = labelled(&stage, "Fold");
    assert_eq!(fold.accessible_expandable(), Some(true));
    click(&stage, &fold);
    stage.shot(1.0);
    stage.advance(80);
    let halfway = after();
    stage.settle();
    let [_, y, _, text] = part(&stage, "Specimens::inside");
    let inside = bounds(&labelled(&stage, "Inside"));
    assert_near(y, closed);
    assert!(text > 36.0, "the text has more than one line");
    assert_near(inside[1], closed + text);
    assert_near(after(), closed + text + inside[3]);
    assert!(closed < halfway && halfway < after(), "it moves there");

    stage.tab();
    stage.key(" ");
    assert_eq!(events.take(), ["toggled", "1"]);
    click(&stage, &fold);
    stage.settle();
    assert_near(after(), closed);
}

#[test]
fn a_scroll_area_follows_the_wheel_the_keys_and_the_focus() {
    let stage = stage("scroll-area", (216.0, 116.0));
    let events = events(&stage);
    // What is out of sight cannot be found, so this is where it would be.
    let top = |row: u16| part(&stage, "ScrollArea::content")[1] + 20.0 + 40.0 * f32::from(row);
    assert_near(top(0), 28.0);
    stage.scroll(100.0, 50.0, -100.0);
    stage.settle();
    assert_near(top(0), 28.0 - 100.0);
    stage.scroll(100.0, 50.0, 1000.0);
    stage.settle();
    assert_near(top(0), 28.0);

    // Tab brings what it goes to into sight.
    for _ in 0..5 {
        stage.tab();
        stage.settle();
    }
    assert!(top(4) >= 8.0 && top(4) + 40.0 <= 108.5, "{}", top(4));
    stage.key(" ");
    assert_eq!(events.take(), ["4"]);

    // Drawing here gives the window its size again, which brings the focused row
    // back into sight.
    for (key, row, y) in [
        (Key::End, 9, 68.0),
        (Key::UpArrow, 9, 108.0),
        (Key::DownArrow, 9, 68.0),
        (Key::Home, 0, 28.0),
        (Key::PageDown, 0, 28.0 - 60.0),
        (Key::PageUp, 0, 28.0),
    ] {
        stage.key(key);
        stage.advance(0);
        assert_near(top(row), y);
    }
}

#[test]
fn a_scroll_bar_only_shows_while_it_is_of_use() {
    let stage = stage("scroll-area", (216.0, 116.0));
    let events = events(&stage);
    let bar = |stage: &Stage| {
        let shot = stage.shot(1.0);
        shot.at(200.5, 16.0) != shot.at(150.0, 16.0)
    };
    let top = || part(&stage, "ScrollArea::content")[1] + 20.0;
    assert!(!bar(&stage));
    stage.scroll(100.0, 50.0, -4.0);
    stage.advance(400);
    assert!(bar(&stage));
    let scrolled = top();
    // Holds it by its thumb, which goes to the end with the pointer.
    stage.press(200.0, 20.0);
    assert_near(top(), scrolled);
    stage.move_to(200.0, 108.0);
    assert_near(top(), 28.0 - 320.0);
    stage.advance(5000);
    let shot = stage.shot(1.0);
    assert_ne!(shot.at(200.5, 98.0), shot.at(150.0, 98.0), "it is held");
    stage.release(200.0, 108.0);
    stage.move_to(100.0, 50.0);
    stage.settle();
    stage.settle();
    let shot = stage.shot(1.0);
    assert_eq!(shot.at(200.5, 98.0), shot.at(150.0, 98.0), "it goes");
    // Then nothing is there to be pressed either: this is the last row.
    assert_eq!(events.take(), [""; 0]);
    stage.press(200.0, 98.0);
    stage.release(200.0, 98.0);
    assert_eq!(events.take(), ["9"]);
}

#[test]
fn a_sidebar_takes_its_share_of_the_window() {
    for (window, pane) in [
        (560.0, 0.0),
        (616.0, 232.0),
        (700.0, 252.0),
        (880.0, 288.0),
        (1000.0, 300.0),
    ] {
        let stage = stage("sidebar-width", (window, 100.0));
        assert_near(part(&stage, "Specimens::beside")[0], 8.0 + pane);
    }
}
