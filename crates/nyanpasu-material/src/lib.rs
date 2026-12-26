//! Material 3 Expressive components, menus and platform setup shared by the
//! application's native Slint windows.
//!
//! The `.slint` library is in `ui/`. A dependent's build script maps it as a
//! library path, from the `DEP_NYANPASU_MATERIAL_PROJECT` this crate's build
//! script exports, and its `.slint` files import
//! `{ Button } from "@nyanpasu-material"`. Every dependent compiles its own copy of
//! the components and so of the `Theme` global; [`apply_theme!`] fills it.
//!
//! Each component is a Cargo feature. One that is off is still in the library
//! by name, but using it is an error that names the feature.

#[cfg(feature = "code-block")]
#[doc(hidden)]
pub mod code_block;
mod font;
#[cfg(feature = "gallery")]
mod gallery;
#[cfg(feature = "highlight-text")]
#[doc(hidden)]
pub mod highlight;
#[cfg(any(feature = "menu", feature = "toast"))]
mod icon;
#[cfg(feature = "material-shape")]
#[doc(hidden)]
pub mod material_shape;
#[cfg(feature = "menu")]
pub mod menu;
pub mod motion;
pub mod placement;
pub mod platform;
#[cfg(feature = "progress")]
#[doc(hidden)]
pub mod progress;
#[cfg(feature = "ripple")]
#[doc(hidden)]
pub mod ripple;
#[cfg(feature = "storage-bar")]
#[doc(hidden)]
pub mod storage_bar;
#[cfg(feature = "testing")]
pub mod testing;
mod theme;
#[cfg(feature = "toast")]
pub mod toast;

/// The windows of the enabled features; without one, nothing is compiled.
#[cfg(any(feature = "gallery", feature = "menu", feature = "toast"))]
pub(crate) mod ui {
    slint::include_modules!();
}

pub use font::{configure_fonts, set_font_language};
#[doc(hidden)]
pub use font::{font_family, mono_font_family};
#[cfg(feature = "gallery")]
pub use gallery::Gallery;
#[cfg(any(feature = "menu", feature = "toast"))]
pub use icon::MenuIcon;
pub use nyanpasu_theme::{Appearance, AppearanceMode};
pub use theme::{ThemeTokens, WindowTheme};
