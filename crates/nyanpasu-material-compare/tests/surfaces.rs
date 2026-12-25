//! What the pictures of the web do not show of the components without a
//! control: long texts, other scripts and what a screen reader learns.

use i_slint_backend_testing::{AccessibleLiveness, AccessibleRole, ElementHandle};
use nyanpasu_material::{AppearanceMode, testing::Snapshot};
use nyanpasu_material_compare::{Stage, bounds, ui};
use slint::ComponentHandle as _;

fn find(stage: &Stage, component: &str) -> ElementHandle {
    ElementHandle::find_by_element_type_name(&stage.window, component)
        .next()
        .unwrap_or_else(|| panic!("there is no {component}"))
}

/// Whether anything is drawn on the lines from `top` to `bottom`.
fn has_ink(shot: &Snapshot, x: (f32, f32), (top, bottom): (f32, f32)) -> bool {
    shot.marks(x, (top, bottom), shot.at(x.0, top)) > 0
}

#[test]
fn long_texts_wrap_and_stay_inside() {
    const LONG: [&str; 3] = [
        "Another program listens on the port of the system proxy already",
        "系统代理的端口已经被另一个程序占用，请换一个端口再试一次",
        "システムプロキシのポートは別のプログラムがすでに使用しています",
    ];
    for text in LONG {
        // The margin below the text, and where the text starts.
        for (component, margin, left) in [
            ("Alert", 13.0, 46.0),
            ("EmptyState", 24.0, 20.0),
            ("CardHeader", 8.0, 12.0),
        ] {
            let height = |text: &str| {
                let stage = Stage::new("wrapped", (296.0, 640.0), AppearanceMode::Light);
                stage.window.set_text(text.into());
                stage.settle();
                (bounds(&find(&stage, component)), stage)
            };
            let ([.., short], _) = height("Short");
            let ([x, y, width, long], stage) = height(text);
            assert!(long > short, "{component}: {text}");
            assert!(x >= 8.0 && x + width <= 288.0, "{component}: {text}");
            for scale in [1.0, 1.5, 2.0] {
                let shot = stage.shot(scale);
                let end = y + long;
                let text_at = (x + left, x + 200.0);
                let below = (end - margin + 2.0, end - 2.0);
                assert!(!has_ink(&shot, text_at, below), "{component}: {text}");
                let last_line = (end - margin - 16.0, end - margin);
                assert!(has_ink(&shot, text_at, last_line), "{component}: {text}");
            }
        }
    }
}

#[test]
fn a_screen_reader_learns_what_they_mean() {
    let stage = Stage::new("meanings", (700.0, 200.0), AppearanceMode::Light);
    let says = |label: &str| {
        ElementHandle::find_by_accessible_label(&stage.window, label)
            .next()
            .map(|element| (element.accessible_role(), element.accessible_live_region()))
    };
    let text = Some(AccessibleRole::Text);
    assert_eq!(says("12 updates").unwrap().0, text);
    assert!(says("12").is_none(), "it has a label instead");
    assert_eq!(says("New").unwrap().0, text);
    assert_eq!(
        says("Taken").unwrap().1,
        Some(AccessibleLiveness::Assertive)
    );
    assert_eq!(says("Nothing").unwrap().1, Some(AccessibleLiveness::Polite));
}

#[test]
fn keys_are_in_letters_of_one_width() {
    let stage = Stage::new("meanings", (700.0, 200.0), AppearanceMode::Light);
    let family = stage.window.global::<ui::Theme>().get_mono_font_family();
    if family.is_empty() {
        eprintln!("this system has no such font");
        return;
    }
    let widths = ElementHandle::find_by_element_type_name(&stage.window, "Kbd")
        .map(|key| key.size().width)
        .collect::<Vec<_>>();
    assert_eq!(widths.len(), 2);
    assert!((widths[0] - widths[1]).abs() < 0.01, "{family}: {widths:?}");
}
