//! The theme the visitor picks: `Look` in `ui/look.slint`.

use nyanpasu_color::{Argb, ThemeSpecVersion, ThemeVariant};
use nyanpasu_material::{Appearance, AppearanceMode, WindowTheme, apply_theme};
use nyanpasu_theme::{DEFAULT_SOURCE, ThemeOptions};
use slint::{Color, ComponentHandle as _, ModelRc, SharedString};

use crate::ui;

/// The source colors on offer.
const SOURCES: [Argb; 6] = [
    DEFAULT_SOURCE,
    Argb::from_rgb(0x67, 0x50, 0xa4),
    Argb::from_rgb(0xb3, 0x26, 0x4a),
    Argb::from_rgb(0xc7, 0x5b, 0x12),
    Argb::from_rgb(0x3b, 0x7d, 0x3f),
    Argb::from_rgb(0x00, 0x7f, 0x86),
];

const VARIANTS: [(ThemeVariant, &str); 9] = [
    (ThemeVariant::TonalSpot, "Tonal spot"),
    (ThemeVariant::Expressive, "Expressive"),
    (ThemeVariant::Fidelity, "Fidelity"),
    (ThemeVariant::Content, "Content"),
    (ThemeVariant::Neutral, "Neutral"),
    (ThemeVariant::Monochrome, "Monochrome"),
    (ThemeVariant::Vibrant, "Vibrant"),
    (ThemeVariant::Rainbow, "Rainbow"),
    (ThemeVariant::FruitSalad, "Fruit salad"),
];

/// The contrast levels Material names.
const CONTRASTS: [(f64, &str); 4] = [
    (-1.0, "Reduced"),
    (0.0, "Standard"),
    (0.5, "Medium"),
    (1.0, "High"),
];

const SPECS: [(ThemeSpecVersion, &str); 2] = [
    (ThemeSpecVersion::V2021, "2021"),
    (ThemeSpecVersion::V2025, "2025"),
];

/// Offers the choices, applies the default theme and then every pick.
pub fn connect(window: &ui::App) {
    let look = window.global::<ui::Look>();
    look.set_sources(ModelRc::from(
        SOURCES.map(|Argb(argb)| Color::from_argb_encoded(argb)),
    ));
    look.set_variants(names(&VARIANTS));
    look.set_contrasts(names(&CONTRASTS));
    look.set_specs(names(&SPECS));
    look.set_contrast(position(&CONTRASTS, &0.0));
    look.set_spec(position(&SPECS, &ThemeSpecVersion::default()));

    let weak = window.as_weak();
    look.on_apply(move || {
        if let Some(window) = weak.upgrade() {
            apply(&window);
        }
    });
    apply(window);
}

fn apply(window: &ui::App) {
    let look = window.global::<ui::Look>();
    let theme = WindowTheme::new(&Appearance {
        options: ThemeOptions {
            source: SOURCES.get(index(look.get_source())).copied(),
            variant: pick(&VARIANTS, look.get_variant()),
            contrast_level: pick(&CONTRASTS, look.get_contrast()),
            spec_version: pick(&SPECS, look.get_spec()),
        },
        mode: match look.get_mode() {
            ui::ThemeMode::System => AppearanceMode::System,
            ui::ThemeMode::Light => AppearanceMode::Light,
            ui::ThemeMode::Dark => AppearanceMode::Dark,
        },
    });
    apply_theme!(window, ui, &theme);
    window
        .global::<ui::Theme>()
        .set_mono_font_family(crate::platform::monospace_font().into());
}

fn names<T>(choices: &[(T, &str)]) -> ModelRc<SharedString> {
    let names: Vec<SharedString> = choices.iter().map(|(_, name)| (*name).into()).collect();
    ModelRc::from(names.as_slice())
}

fn position<T: PartialEq>(choices: &[(T, &str)], value: &T) -> i32 {
    choices
        .iter()
        .position(|(choice, _)| choice == value)
        .map_or(0, |index| index as i32)
}

fn pick<T: Copy>(choices: &[(T, &str)], selected: i32) -> T {
    choices.get(index(selected)).unwrap_or(&choices[0]).0
}

fn index(selected: i32) -> usize {
    usize::try_from(selected).unwrap_or_default()
}
