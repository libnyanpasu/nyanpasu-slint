//! Holds the colors, corner radii and springs against the values in the web's
//! source, which `compare/capture.mjs` collects in `tokens.json`.

use std::{collections::BTreeMap, fs};

use nyanpasu_material::AppearanceMode;
use nyanpasu_material_compare::{Stage, bounds, compare_file, theme, ui};
use serde::Deserialize;
use slint::ComponentHandle as _;

#[derive(Deserialize)]
struct Tokens {
    colors: BTreeMap<String, BTreeMap<String, String>>,
    radii: BTreeMap<String, f32>,
    springs: BTreeMap<String, Spring>,
}

/// Of a mass of 1.
#[derive(Clone, Copy, Deserialize)]
struct Spring {
    stiffness: f32,
    damping: f32,
}

impl Spring {
    fn duration_ms(self) -> f32 {
        std::f32::consts::TAU / self.stiffness.sqrt() * 1000.0
    }

    /// How far it is after `ms` on the way from 0 to 1. For one that
    /// overshoots.
    fn position(self, ms: f32) -> f32 {
        let time = ms / 1000.0;
        let decay = self.damping / 2.0;
        let frequency = (self.stiffness - decay * decay).sqrt();
        let (sin, cos) = (frequency * time).sin_cos();
        1.0 - (-decay * time).exp() * (cos + decay / frequency * sin)
    }
}

fn web() -> Tokens {
    let text = fs::read_to_string(compare_file("reference/tokens.json")).unwrap();
    serde_json::from_str(&text).unwrap()
}

/// The colors of a theme by the names that the web has for them.
macro_rules! named_colors {
    (
        [$tokens:expr]
        roles { $($role:ident)+ }
        derived { $($derived:ident)+ }
        fixed { $($fixed:ident)+ }
        syntax { $($syntax:ident = $syntax_name:ident)+ }
    ) => {
        [
            $((stringify!($role), $tokens.$role),)+
            $((stringify!($fixed), $tokens.$fixed),)+
        ]
        .map(|(name, color)| (name.replace('_', "-"), color))
    };
}

#[test]
fn the_colors_are_those_of_the_web() {
    let web = web().colors;
    let theme = theme(AppearanceMode::Light);
    for (mode, tokens) in [("light", theme.light), ("dark", theme.dark)] {
        let ours = nyanpasu_material::__tokens!([named_colors] tokens);
        for (name, color) in &ours {
            // The dark mode of the web leaves some out that it does not change.
            let expected = web[mode].get(name).unwrap_or_else(|| &web["light"][name]);
            let color = format!(
                "#{:02x}{:02x}{:02x}",
                color.red(),
                color.green(),
                color.blue()
            );
            assert_eq!(color, *expected, "{name} in {mode}");
        }
        for name in web[mode].keys() {
            assert!(
                name == "surface" || ours.iter().any(|(ours, _)| ours == name),
                "the web has a color {name}"
            );
        }
    }
}

#[test]
fn the_corners_are_those_of_the_web() {
    let stage = Stage::new("switch-on", (68.0, 48.0), AppearanceMode::Light);
    let shape = stage.window.global::<ui::Shape>();
    let ours = [
        ("extra-small", shape.get_extra_small()),
        ("small", shape.get_small()),
        ("medium", shape.get_medium()),
        ("large", shape.get_large()),
        ("large-increased", shape.get_large_increased()),
        ("extra-large", shape.get_extra_large()),
        ("extra-large-increased", shape.get_extra_large_increased()),
        ("extra-extra-large", shape.get_extra_extra_large()),
    ];
    let ours = ours.map(|(name, radius)| (name.to_owned(), radius));
    assert_eq!(BTreeMap::from(ours), web().radii);
}

/// Slint does not hand out an easing, so this reads the file.
#[test]
fn the_springs_are_those_of_the_web() {
    let source = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../nyanpasu-material/ui/theme.slint"
    );
    let source = fs::read_to_string(source).unwrap();
    let value = |start: String, end: &str| -> f32 {
        let (_, rest) = source
            .split_once(&start)
            .unwrap_or_else(|| panic!("there is no `{start}`"));
        rest.split_once(end).unwrap().0.parse().unwrap()
    };
    let web = web().springs;
    for (ours, theirs) in [
        ("expressive-fast-spatial", "expressive.fastSpatial"),
        ("expressive-default-spatial", "expressive.defaultSpatial"),
        ("expressive-slow-spatial", "expressive.slowSpatial"),
        ("standard-fast-spatial", "standard.fastSpatial"),
        ("standard-default-spatial", "standard.defaultSpatial"),
        ("standard-slow-spatial", "standard.slowSpatial"),
        // The web has these twice, with the same values.
        ("fast-effects", "expressive.fastEffects"),
        ("fast-effects", "standard.fastEffects"),
        ("default-effects", "expressive.defaultEffects"),
        ("default-effects", "standard.defaultEffects"),
        ("slow-effects", "expressive.slowEffects"),
        ("slow-effects", "standard.slowEffects"),
    ] {
        let spring = web[theirs];
        let duration = value(
            format!("<duration> {ours}: Theme.reduced-motion ? 0ms : "),
            "ms;",
        );
        assert!((duration - spring.duration_ms()).abs() < 0.01, "{ours}");
        let bounce = value(format!("<easing> {ours}-easing: spring("), ");");
        let expected = 1.0 - spring.damping / (2.0 * spring.stiffness.sqrt());
        assert!((bounce - expected).abs() < 0.0001, "{ours}");
    }
}

#[test]
fn the_switch_moves_like_on_the_web() {
    let spring = web().springs["SWITCH_THUMB_SPRING"];
    let stage = Stage::new("switch-off", (68.0, 48.0), AppearanceMode::Light);
    let thumb = || bounds(&stage.part("Switch::thumb").unwrap())[0];
    let (off, on) = (thumb(), 32.0);
    stage.tab();
    stage.key(" ");
    stage.shot(1.0);
    for step in 1..=20 {
        stage.advance(20);
        #[allow(clippy::cast_precision_loss)]
        let expected = off + (on - off) * spring.position((step * 20) as f32);
        let x = thumb();
        assert!(
            (x - expected).abs() < 0.1,
            "after {} ms at {x}, on the web at {expected}",
            step * 20
        );
    }
}
