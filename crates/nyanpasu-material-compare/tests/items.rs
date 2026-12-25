//! What the rows and the texts do for the pointer, the keys, a screen reader
//! and over time.

use std::{cell::Cell, rc::Rc};

use i_slint_backend_testing::{AccessibleRole, ElementHandle};
use nyanpasu_material::AppearanceMode;
use nyanpasu_material_compare::{Stage, bounds};
use slint::platform::Key;

const ROW: (f32, f32) = (316.0, 102.0);

fn stage(specimen: &str, size: (f32, f32)) -> Stage {
    Stage::new(specimen, size, AppearanceMode::Light)
}

/// How often the row toggled and how often it opened.
fn counts(stage: &Stage) -> (Rc<Cell<u32>>, Rc<Cell<u32>>) {
    let (toggled, opened) = <(Rc<Cell<u32>>, Rc<Cell<u32>>)>::default();
    let (toggles, opens) = (toggled.clone(), opened.clone());
    stage
        .window
        .on_toggled(move || toggles.set(toggles.get() + 1));
    stage.window.on_opened(move || opens.set(opens.get() + 1));
    (toggled, opened)
}

fn click(stage: &Stage, x: f32, y: f32) {
    stage.press(x, y);
    stage.release(x, y);
}

fn labelled(stage: &Stage, label: &str) -> Vec<ElementHandle> {
    ElementHandle::find_by_accessible_label(&stage.window, label).collect()
}

#[test]
fn an_action_answers_to_pointer_keys_and_screen_reader() {
    let stage = stage("item-action", ROW);
    let (clicks, _) = counts(&stage);
    let row = stage.component();
    assert_eq!(row.accessible_role(), Some(AccessibleRole::Button));
    assert_eq!(row.accessible_label().as_deref(), Some("System proxy"));
    assert_eq!(row.accessible_value().as_deref(), Some("7890"));
    click(&stage, 40.0, 40.0);
    stage.key(" ");
    stage.key(Key::Return);
    row.invoke_accessible_default_action();
    assert_eq!(clicks.get(), 4);

    stage.window.set_enabled(false);
    click(&stage, 40.0, 40.0);
    stage.key(" ");
    row.invoke_accessible_default_action();
    assert_eq!(clicks.get(), 4, "a disabled row stays");
}

#[test]
fn a_switch_row_toggles_wherever_it_is_clicked() {
    let stage = stage("item-switch", (316.0, 88.0));
    let (toggles, _) = counts(&stage);
    let [x, y, width, height] = bounds(&stage.part("Switch::track").unwrap());
    click(&stage, 60.0, 44.0);
    click(&stage, x + width / 2.0, y + height / 2.0);
    // The click took the focus to the switch.
    stage.key(" ");
    assert_eq!(toggles.get(), 3);
    let control = stage.part("ItemSwitch::control").unwrap();
    assert_eq!(control.accessible_label().as_deref(), Some("System proxy"));
    assert_eq!(control.accessible_checked(), Some(false));

    let stage = self::stage("item-switch-loading", (316.0, 88.0));
    let (toggles, _) = counts(&stage);
    click(&stage, 60.0, 44.0);
    stage.key(" ");
    assert_eq!(toggles.get(), 0, "it waits");
}

#[test]
fn a_split_row_opens_only_while_it_is_on() {
    let stage = stage("item-split-switch", (316.0, 88.0));
    let (toggles, opens) = counts(&stage);
    let [x, y, width, height] = bounds(&stage.part("Switch::track").unwrap());
    let switch = (x + width / 2.0, y + height / 2.0);
    let details = stage.part("ItemSplitSwitch::details").unwrap();
    click(&stage, 60.0, 44.0);
    // Between the line and the switch.
    click(&stage, x - 8.0, 44.0);
    stage.key(Key::Return);
    details.invoke_accessible_default_action();
    assert_eq!((toggles.get(), opens.get()), (0, 4));

    click(&stage, switch.0, switch.1);
    assert_eq!((toggles.get(), opens.get()), (1, 4));
    assert_eq!(details.accessible_enabled(), Some(false));
    click(&stage, 60.0, 44.0);
    details.invoke_accessible_default_action();
    assert_eq!((toggles.get(), opens.get()), (1, 4), "it is off");
}

#[test]
fn a_breadcrumb_leads_back_but_not_to_its_own_page() {
    let stage = stage("breadcrumb", (316.0, 44.0));
    let went = Rc::new(Cell::new(None));
    let target = went.clone();
    stage
        .window
        .on_changed(move |index| target.set(Some(index)));
    let link = labelled(&stage, "Settings").remove(0);
    assert_eq!(link.accessible_role(), Some(AccessibleRole::Button));
    link.invoke_accessible_default_action();
    assert_eq!(went.take(), Some(0.0));
    click(&stage, 30.0, 22.0);
    assert_eq!(went.take(), Some(0.0));
    stage.key(Key::Return);
    assert_eq!(went.take(), Some(0.0));

    let page = labelled(&stage, "System proxy").remove(0);
    assert_eq!(page.accessible_role(), Some(AccessibleRole::Text));
    let [x, y, width, height] = bounds(&page);
    click(&stage, x + width / 2.0, y + height / 2.0);
    assert_eq!(went.take(), None);
    assert_eq!(labelled(&stage, "More").len(), 1);
}

#[test]
fn long_texts_wrap() {
    for text in [
        "Another program listens on the port of the system proxy already",
        "系统代理的端口已经被另一个程序占用，请换一个端口再试一次",
        "システムプロキシのポートは別のプログラムがすでに使用しています",
    ] {
        for component in ["ItemAction", "HighlightText", "StorageBar", "Breadcrumb"] {
            let [short, long] = ["Short", text].map(|text| {
                let stage = stage("wrapped-items", (316.0, 640.0));
                stage.window.set_text(text.into());
                stage.settle();
                let found = ElementHandle::find_by_element_type_name(&stage.window, component)
                    .next()
                    .unwrap();
                bounds(&found)
            });
            assert!(long[3] > short[3], "{component}: {text}");
            assert!(long[0] + long[2] <= 308.0, "{component}: {text}");
        }
    }
}

#[test]
fn a_shape_spins_and_comes_to_rest() {
    let stage = stage("spinning", (80.0, 80.0));
    let still = |stage: &Stage| {
        let before = stage.shot(2.0);
        stage.advance(100);
        before.pixels().as_slice() == stage.shot(2.0).pixels().as_slice()
    };
    assert!(still(&stage));
    let rest = stage.shot(2.0);
    stage.window.set_spinning(true);
    stage.advance(1);
    stage.shot(2.0);
    stage.advance(200);
    assert!(!still(&stage), "it spins");
    stage.advance(5000);
    assert!(!still(&stage), "it goes on");
    stage.window.set_spinning(false);
    stage.advance(1);
    stage.shot(2.0);
    stage.advance(50);
    assert!(!still(&stage), "it coasts");
    stage.advance(1000);
    stage.shot(2.0);
    assert!(still(&stage));
    assert_eq!(
        stage.shot(2.0).pixels().as_slice(),
        rest.pixels().as_slice()
    );
}
