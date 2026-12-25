//! What the navigation, the folding parts and the scrolling do for the pointer,
//! the keys, a screen reader and over time.

use std::{cell::RefCell, rc::Rc};

use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use nyanpasu_material::AppearanceMode;
use nyanpasu_material_compare::{Stage, bounds};
use slint::platform::Key;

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
fn the_arrows_change_the_tab_and_pass_disabled_ones() {
    let on = |stage: &Stage, name| labelled(stage, name).accessible_item_selected();
    let gap = stage("animated-tabs-gap", (262.0, 60.0));
    let told = events(&gap);
    assert_eq!(
        labelled(&gap, "Run").accessible_role(),
        Some(AccessibleRole::Tab)
    );
    gap.tab();
    for (key, to) in [
        (Key::RightArrow, "2"),
        (Key::RightArrow, "0"),
        (Key::LeftArrow, "2"),
        (Key::Home, "0"),
        (Key::End, "2"),
    ] {
        gap.key(key);
        gap.settle();
        assert_eq!(told.take(), [to]);
    }
    assert_eq!(on(&gap, "Sort"), Some(true));
    click(&gap, &labelled(&gap, "Run"));
    gap.key(Key::End);
    gap.settle();
    assert_eq!(told.take(), [""; 0], "it is the last already");
    click(&gap, &labelled(&gap, "Apply"));
    assert_eq!(told.take(), ["0"]);
}

#[test]
fn the_mark_slides_to_what_is_picked() {
    for (specimen, size, mark, x) in [
        ("animated-tabs", (262.0, 60.0), "AnimatedTabs::mark", 12.0),
        (
            "bottom-navigation",
            (416.0, 96.0),
            "BottomNavigation::pill",
            40.0,
        ),
    ] {
        let stage = stage(specimen, size);
        let events = events(&stage);
        let [start, ..] = part(&stage, mark);
        stage.press(x, 40.0);
        stage.release(x, 40.0);
        assert_eq!(events.take(), ["0"]);
        stage.shot(1.0);
        assert_near(part(&stage, mark)[0], start);
        stage.advance(60);
        let moving = part(&stage, mark)[0];
        assert!(moving < start, "{specimen}: it moves");
        stage.settle();
        let [end, y, width, height] = part(&stage, mark);
        assert!(end < moving, "{specimen}");
        assert!(end < x && x < end + width && y < 40.0 && 40.0 < y + height);
    }
}

#[test]
fn a_bottom_navigation_goes_to_its_places() {
    let stage = stage("bottom-navigation", (416.0, 96.0));
    let events = events(&stage);
    let places: Vec<_> = ["Filter", "Sort"]
        .iter()
        .flat_map(|name| ElementHandle::find_by_accessible_label(&stage.window, name))
        .collect();
    let [first, third, second, last] = &places[..] else {
        panic!("there are four places");
    };
    assert_eq!(second.accessible_item_selected(), Some(true));
    assert_eq!(second.accessible_description().as_deref(), Some("42"));
    click(&stage, second);
    click(&stage, third);
    click(&stage, last);
    last.invoke_accessible_default_action();
    first.invoke_accessible_default_action();
    assert_eq!(events.take(), ["2", "0"]);
    // On from the third, past the last, which is disabled.
    stage.tab();
    stage.tab();
    stage.key(" ");
    assert_eq!(events.take(), ["1"]);
}

#[test]
fn a_navigation_sidebar_closes_to_a_rail() {
    let stage = stage("navigation-sidebar", (216.0, 316.0));
    let events = events(&stage);
    let width = || {
        stage.settle();
        bounds(&stage.component())[2]
    };
    let toggle = labelled(&stage, "Save");
    assert_eq!(toggle.accessible_expanded(), Some(true));
    let [_, _, button, height] = bounds(&labelled(&stage, "Run"));
    assert_eq!([button, height], [184.0, 44.0]);
    click(&stage, &labelled(&stage, "Run"));
    assert_eq!(
        labelled(&stage, "Run").accessible_item_selected(),
        Some(true)
    );
    click(&stage, &toggle);
    assert_eq!(events.take(), ["1", "toggled"]);
    let _ = width();
    let [_, _, button, height] = bounds(&labelled(&stage, "Run"));
    assert_eq!([button, height], [72.0, 72.0]);
    assert_eq!(bounds(&toggle)[2..], [72.0, 44.0]);
    assert_eq!(toggle.accessible_expanded(), Some(false));
}

#[test]
fn a_floating_sidebar_leaves_the_page_where_it_is() {
    let stage = stage("slider-sidebar-floating", (416.0, 216.0));
    let events = events(&stage);
    let edges = || {
        stage.settle();
        // What has no room is not there for a screen reader either.
        let label = stage.part("SliderSidebarLabel::whole").is_some();
        let [_, _, width, _] = part(&stage, "Specimens::slider");
        (width, part(&stage, "Specimens::beyond")[0], label)
    };
    assert_eq!(edges(), (64.0, 72.0, false));
    click(&stage, &labelled(&stage, "Menu"));
    assert_eq!(edges(), (280.0, 288.0, true));
    stage.window.set_late(true);
    assert_eq!(edges(), (64.0, 72.0, true), "it lies above the page");
    assert_eq!(events.take(), [""; 0]);
}

#[test]
fn the_large_title_goes_when_the_page_scrolls() {
    let stage = stage("app-bar-long", (216.0, 260.0));
    let height = || part(&stage, "AppBar::below")[3];
    let bar = || bounds(&stage.component());
    let title = height();
    assert!(title > 40.0, "it has more than one line");
    let _ = bar();
    let whole = || {
        stage.settle();
        // The whole bar ends below its lowest pixel that is not the canvas.
        let shot = stage.shot(1.0);
        (0..260_u32)
            .rev()
            .find(|y| shot.at(12.0, *y as f32) != shot.at(2.0, *y as f32))
            .map_or(0, |y| y + 1)
    };
    let open = whole();
    assert!(open >= 8 + 65 + 24 + title as u32 - 1, "{open} is not all");
    stage.window.set_late(true);
    assert_eq!(whole(), 8 + 65);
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
