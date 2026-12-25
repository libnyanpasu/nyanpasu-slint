//! The application's theme, computed from a source color.
//!
//! The web UI and native windows share it, so both show the same colors for the
//! same settings.

mod appearance;
mod hct;
#[cfg(feature = "image")]
mod image_source;
mod syntax;
mod theme;

pub use appearance::{Appearance, AppearanceMode};
pub use hct::{HctColor, argb_of, hct_of};
#[cfg(feature = "image")]
pub use image_source::{ImageSourceError, source_colors_from_image};
pub use syntax::SyntaxColors;
pub use theme::{DEFAULT_SOURCE, Schemes, SyntaxSchemes, Theme, ThemeOptions, generate};
