use nyanpasu_color::{Argb, ColorScheme, Mode};
use nyanpasu_theme::{Appearance, SyntaxColors, generate};
use slint::Color;

/// Calls the macro in the brackets with every field of `Tokens` in `ui/theme.slint`:
/// the one list of them on the Rust side. A `syntax` field stands beside its
/// name in `SyntaxColors`.
#[doc(hidden)]
#[macro_export]
macro_rules! __tokens {
    ([$($then:tt)+] $($argument:tt)*) => {
        $($then)+! {
            [$($argument)*]
            roles {
                primary on_primary primary_container on_primary_container secondary on_secondary
                secondary_container on_secondary_container tertiary on_tertiary
                tertiary_container on_tertiary_container error on_error error_container
                on_error_container background on_background on_surface surface_dim
                surface_bright surface_container_lowest surface_container_low surface_container
                surface_container_high surface_container_highest surface_variant
                on_surface_variant surface_tint outline outline_variant shadow scrim
                inverse_surface inverse_on_surface inverse_primary primary_fixed
                primary_fixed_dim on_primary_fixed on_primary_fixed_variant secondary_fixed
                secondary_fixed_dim on_secondary_fixed on_secondary_fixed_variant tertiary_fixed
                tertiary_fixed_dim on_tertiary_fixed on_tertiary_fixed_variant
            }
            derived { canvas card surface surface_low surface_highest }
            fixed {
                red_container on_red_container orange_container on_orange_container
                yellow_container on_yellow_container green_container on_green_container
                cyan_container on_cyan_container blue_container on_blue_container
                purple_container on_purple_container pink_container on_pink_container tc ok warn
                series_1 series_2 series_3 series_4 series_5
            }
            syntax {
                syntax_foreground = foreground
                syntax_comment = comment
                syntax_keyword = keyword
                syntax_function = function
                syntax_constant = constant
                syntax_string = string
                syntax_string_expression = string_expression
                syntax_parameter = parameter
                syntax_punctuation = punctuation
                syntax_link = link
                syntax_inserted = inserted
                syntax_deleted = deleted
                syntax_changed = changed
            }
        }
    };
}

macro_rules! declare_tokens {
    (
        []
        roles { $($role:ident)+ }
        derived { $($derived:ident)+ }
        fixed { $($fixed:ident)+ }
        syntax { $($syntax:ident = $syntax_name:ident)+ }
    ) => {
        /// The colors of the `Tokens` struct in `ui/theme.slint`, which says
        /// what each is for.
        #[derive(Debug, Clone, Copy, PartialEq)]
        pub struct ThemeTokens {
            $(pub $role: Color,)+
            $(pub $derived: Color,)+
            $(pub $fixed: Color,)+
            $(pub $syntax: Color,)+
        }

        /// The colors that depend on the mode but not on the theme.
        struct FixedColors {
            $($fixed: u32,)+
        }

        impl ThemeTokens {
            fn new(scheme: &ColorScheme, syntax: &SyntaxColors, mode: Mode) -> Self {
                let (canvas, card, fixed) = match mode {
                    Mode::Light => (
                        scheme.surface_container_low,
                        scheme.surface_container_lowest,
                        &LIGHT,
                    ),
                    Mode::Dark => (scheme.background, scheme.surface_container, &DARK),
                };
                Self {
                    $($role: color(scheme.$role),)+
                    canvas: color(canvas),
                    card: color(card),
                    surface: color(scheme.surface_container_high),
                    surface_low: color(scheme.surface_container_low),
                    surface_highest: color(scheme.surface_container_highest),
                    $($fixed: Color::from_argb_encoded(0xff00_0000 | fixed.$fixed),)+
                    $($syntax: color(syntax.$syntax_name),)+
                }
            }
        }
    };
}

__tokens!([declare_tokens]);

/// Copies [`ThemeTokens`] into the `Tokens` of a component.
#[doc(hidden)]
#[macro_export]
macro_rules! __copy_tokens {
    (
        [$ui:ident, $from:expr]
        roles { $($role:ident)+ }
        derived { $($derived:ident)+ }
        fixed { $($fixed:ident)+ }
        syntax { $($syntax:ident = $syntax_name:ident)+ }
    ) => {
        $ui::Tokens {
            $($role: $from.$role,)+
            $($derived: $from.$derived,)+
            $($fixed: $from.$fixed,)+
            $($syntax: $from.$syntax,)+
        }
    };
}

/// From the web's `theme.css` and `tokens.css`, as `0xrrggbb`.
const LIGHT: FixedColors = FixedColors {
    red_container: 0xff_dad7,
    on_red_container: 0x41_0004,
    orange_container: 0xff_dcc6,
    on_orange_container: 0x30_1400,
    yellow_container: 0xff_df91,
    on_yellow_container: 0x24_1a00,
    green_container: 0x94_f8ab,
    on_green_container: 0x00_210c,
    cyan_container: 0xb3_ebff,
    on_cyan_container: 0x00_1f27,
    blue_container: 0xdb_e1ff,
    on_blue_container: 0x00_174c,
    purple_container: 0xee_dcff,
    on_purple_container: 0x29_0054,
    pink_container: 0xff_d8e6,
    on_pink_container: 0x3d_0023,
    tc: 0x74_777f,
    ok: 0x1b_6d3b,
    warn: 0x8a_5100,
    series_1: 0x25_7de0,
    series_2: 0xf4_7230,
    series_3: 0x00_b894,
    series_4: 0xf2_a600,
    series_5: 0xee_7fac,
};

const DARK: FixedColors = FixedColors {
    red_container: 0x85_2221,
    on_red_container: 0xff_dad7,
    orange_container: 0x71_3700,
    on_orange_container: 0xff_dcc6,
    yellow_container: 0x59_4400,
    on_yellow_container: 0xff_df91,
    green_container: 0x00_5226,
    on_green_container: 0x94_f8ab,
    cyan_container: 0x00_4e5f,
    on_cyan_container: 0xb3_ebff,
    blue_container: 0x00_3da9,
    on_blue_container: 0xdb_e1ff,
    purple_container: 0x5d_289c,
    on_purple_container: 0xee_dcff,
    pink_container: 0x85_1855,
    on_pink_container: 0xff_d8e6,
    tc: 0x8e_9099,
    ok: 0x7b_dc95,
    warn: 0xff_b870,
    series_1: 0x33_8ced,
    series_2: 0xe7_6624,
    series_3: 0x00_a888,
    series_4: 0xd2_8e05,
    series_5: 0xe2_4d8b,
};

/// The colors of both modes and the mode to show, ready for [`apply_theme!`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindowTheme {
    pub mode: nyanpasu_theme::AppearanceMode,
    pub light: ThemeTokens,
    pub dark: ThemeTokens,
}

impl WindowTheme {
    /// Computes the colors for `appearance`.
    #[must_use]
    pub fn new(appearance: &Appearance) -> Self {
        let nyanpasu_theme::Theme {
            schemes, syntax, ..
        } = generate(&appearance.options);
        Self {
            mode: appearance.mode,
            light: ThemeTokens::new(&schemes.light, &syntax.light, Mode::Light),
            dark: ThemeTokens::new(&schemes.dark, &syntax.dark, Mode::Dark),
        }
    }
}

impl Default for WindowTheme {
    /// The default colors, following the system's light or dark mode.
    fn default() -> Self {
        Self::new(&Appearance::default())
    }
}

fn color(Argb(argb): Argb) -> Color {
    Color::from_argb_encoded(argb)
}

/// Fills the `Theme` global of `$component` from a [`WindowTheme`]. `$ui` is
/// the module in scope that holds the component's generated types; the
/// component's `.slint` file re-exports `Theme`, `Tokens` and `ThemeMode`.
#[macro_export]
macro_rules! apply_theme {
    ($component:expr, $ui:ident, $theme:expr) => {{
        let theme: &$crate::WindowTheme = $theme;
        let tokens =
            |tokens: &$crate::ThemeTokens| $crate::__tokens!([$crate::__copy_tokens] $ui, tokens);
        let global = ::slint::ComponentHandle::global::<$ui::Theme>($component);
        global.set_light(tokens(&theme.light));
        global.set_dark(tokens(&theme.dark));
        global.set_font_family($crate::font_family().into());
        global.set_mono_font_family($crate::mono_font_family().into());
        global.set_gpu_renderer($crate::platform::is_gpu_renderer());
        global.set_reduced_transparency($crate::platform::prefers_reduced_transparency());
        global.set_mode(match theme.mode {
            $crate::AppearanceMode::System => $ui::ThemeMode::System,
            $crate::AppearanceMode::Light => $ui::ThemeMode::Light,
            $crate::AppearanceMode::Dark => $ui::ThemeMode::Dark,
        });
        $crate::__apply_ripple!(global);
        $crate::__apply_progress!(global);
        $crate::__apply_highlight_text!(global, $ui);
        $crate::__apply_material_shape!(global);
        $crate::__apply_storage_bar!(global);
        $crate::__apply_code_block!(global);
    }};
}

/// Syncs a [`crate::platform::GlassOutcome`] to the `Theme` global of
/// `$component`, enabling frosted glass tinting and OS corner-radius alignment
/// (for example 8px on Windows 11 Acrylic).
#[macro_export]
macro_rules! apply_glass {
    ($component:expr, $ui:ident, $outcome:expr) => {{
        let outcome: $crate::platform::GlassOutcome = $outcome;
        let global = ::slint::ComponentHandle::global::<$ui::Theme>($component);
        global.set_native_glass(outcome.active);
        global.set_glass_corner_radius(outcome.corner_radius_override.unwrap_or(0.0));
    }};
}

/// Turns the ripple of a `Theme` global on. The feature is this crate's, so
/// the definition depends on it rather than the expansion.
#[cfg(feature = "ripple")]
#[doc(hidden)]
#[macro_export]
macro_rules! __apply_ripple {
    ($global:ident) => {
        $global.on_ripple_frame(|frame| {
            $crate::ripple::render(&$crate::ripple::Frame {
                width: frame.width,
                height: frame.height,
                corner_radii: [
                    frame.top_left_radius,
                    frame.top_right_radius,
                    frame.bottom_right_radius,
                    frame.bottom_left_radius,
                ],
                touch_x: frame.touch_x,
                touch_y: frame.touch_y,
                entered: frame.entered,
                exited: frame.exited,
                seed: frame.seed,
                tint: frame.tint,
                centers: frame.centers,
                opacity: frame.opacity,
                sparkle_opacity: frame.sparkle_opacity,
                radius_scale: frame.radius_scale,
            })
        });
        $global.on_ripple_added($crate::ripple::add_wave);
        $global.on_ripple_ended(|waves, id| {
            $crate::ripple::remove_wave(&waves, |wave| wave.id == id);
        });
        $global.set_ripple(true);
    };
}

#[cfg(not(feature = "ripple"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __apply_ripple {
    ($global:ident) => {};
}

/// Lets the wavy ring of `CircularProgress` compute its shape, which takes a
/// loop.
#[cfg(feature = "progress")]
#[doc(hidden)]
#[macro_export]
macro_rules! __apply_progress {
    ($global:ident) => {
        $global.on_wavy_ring(|radius, amplitude, start, end, phase| {
            $crate::progress::wavy_ring(radius, amplitude, start, end, phase).into()
        });
    };
}

#[cfg(not(feature = "progress"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __apply_progress {
    ($global:ident) => {};
}

/// Lets `HighlightText` divide its text.
#[cfg(feature = "highlight-text")]
#[doc(hidden)]
#[macro_export]
macro_rules! __apply_highlight_text {
    ($global:ident, $ui:ident) => {
        $global.on_highlight(|text, search| {
            $crate::highlight::pieces(&text, &search)
                .into_iter()
                .map(|piece| $ui::HighlightPiece {
                    text: piece.text.into(),
                    marked: piece.marked,
                    starts: piece.starts,
                    ends: piece.ends,
                })
                .collect::<::std::vec::Vec<_>>()
                .as_slice()
                .into()
        });
    };
}

#[cfg(not(feature = "highlight-text"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __apply_highlight_text {
    ($global:ident, $ui:ident) => {};
}

/// Lets `MaterialShape` compute its outline.
#[cfg(feature = "material-shape")]
#[doc(hidden)]
#[macro_export]
macro_rules! __apply_material_shape {
    ($global:ident) => {
        $global.on_petals(|petals, depth, squareness, turn| {
            $crate::material_shape::outline(petals as f32, depth, squareness, turn).into()
        });
    };
}

#[cfg(not(feature = "material-shape"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __apply_material_shape {
    ($global:ident) => {};
}

/// Lets `StorageBar` divide its track.
#[cfg(feature = "storage-bar")]
#[doc(hidden)]
#[macro_export]
macro_rules! __apply_storage_bar {
    ($global:ident) => {
        $global.on_storage_shares(|segments, width| {
            let values = ::slint::Model::iter(&segments)
                .map(|segment| segment.value)
                .collect::<::std::vec::Vec<_>>();
            $crate::storage_bar::segments(&values, width)
                .into_iter()
                .flat_map(|(x, width)| [x, width])
                .collect::<::std::vec::Vec<_>>()
                .as_slice()
                .into()
        });
    };
}

#[cfg(not(feature = "storage-bar"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __apply_storage_bar {
    ($global:ident) => {};
}

/// Lets `CodeBlock` divide its code into lines.
#[cfg(feature = "code-block")]
#[doc(hidden)]
#[macro_export]
macro_rules! __apply_code_block {
    ($global:ident) => {
        $global.on_code_lines(|code| {
            $crate::code_block::lines(&code)
                .into_iter()
                .map(::slint::SharedString::from)
                .collect::<::std::vec::Vec<_>>()
                .as_slice()
                .into()
        });
    };
}

#[cfg(not(feature = "code-block"))]
#[doc(hidden)]
#[macro_export]
macro_rules! __apply_code_block {
    ($global:ident) => {};
}
