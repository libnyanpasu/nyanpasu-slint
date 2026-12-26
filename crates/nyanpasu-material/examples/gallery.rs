use std::error::Error;

use nyanpasu_material::{
    Gallery, WindowTheme, configure_fonts,
    platform::{BackendOptions, select_overlay_backend_with},
};

fn main() -> Result<(), Box<dyn Error>> {
    select_overlay_backend_with(BackendOptions {
        text_input: true,
        ..Default::default()
    })?;
    configure_fonts("zh-cn");
    Gallery::new(&WindowTheme::default())?.run()?;
    Ok(())
}
