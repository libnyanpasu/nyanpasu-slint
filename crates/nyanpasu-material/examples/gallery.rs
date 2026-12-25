//! Shows the component library in a window.

use nyanpasu_material::{
    Gallery, WindowTheme, configure_fonts,
    platform::{BackendOptions, select_overlay_backend_with},
};

fn main() -> Result<(), slint::PlatformError> {
    select_overlay_backend_with(BackendOptions { text_input: true })?;
    configure_fonts("zh-cn");
    Gallery::new(&WindowTheme::default())?.run()
}
