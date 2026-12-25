//! What differs between the program and the web page: the backend and the fonts.

use slint::PlatformError;

/// Makes winit the backend, on the page's canvas in the browser. The renderer is
/// the one the component crates build in: software on Windows and macOS,
/// OpenGL elsewhere.
pub fn select_backend() -> Result<(), PlatformError> {
    let builder = i_slint_backend_winit::Backend::builder();
    // The other way to enter the event loop of a page is to throw an exception.
    #[cfg(target_family = "wasm")]
    let builder = builder.with_spawn_event_loop(true);
    slint::platform::set_platform(Box::new(builder.build()?))
        .map_err(|error| PlatformError::from(error.to_string()))
}

/// The fonts `web/build.sh` embeds, named in `build.rs`.
const EMBEDDED_FONTS: &[&[u8]] = include!(concat!(env!("OUT_DIR"), "/fonts.rs"));

/// Registers the embedded fonts and sets up the ones of the components.
pub fn configure_fonts() {
    let mut collection = slint::fontique_012::shared_collection();
    for font in EMBEDDED_FONTS {
        collection.register_fonts(font.to_vec().into(), None);
    }
    // Finds the embedded CJK family by its name.
    nyanpasu_material::configure_fonts("zh-cn");
}

/// The font of logs and code.
pub fn monospace_font() -> String {
    if cfg!(target_family = "wasm") {
        "Noto Sans Mono CJK SC".to_owned()
    } else {
        nyanpasu_slint::monospace_font()
    }
}
