use std::{
    env,
    path::{Path, PathBuf},
};

/// Names a directory with the fonts `web/build.sh` cuts down for the browser,
/// which has no system fonts to offer.
const FONT_DIR: &str = "NYANPASU_GALLERY_FONTS";

fn main() {
    let material = project("DEP_NYANPASU_MATERIAL_PROJECT");
    let fluent = project("DEP_NYANPASU_SLINT_PROJECT");
    // The menu and toast windows are not part of the library: applications
    // open them from Rust. The gallery puts them on a page instead.
    let windows = material.parent().unwrap().to_owned();
    let config = slint_build::CompilerConfiguration::new()
        .with_style("fluent".into())
        .with_edition((1, 19))
        .with_library_paths(
            [
                ("nyanpasu-material".into(), material),
                ("nyanpasu-material-windows".into(), windows),
                ("nyanpasu-slint".into(), fluent),
            ]
            .into(),
        );
    slint_build::compile_with_config("ui/app.slint", config).expect("the gallery compiles");

    embed_fonts();
}

fn project(variable: &str) -> PathBuf {
    env::var_os(variable)
        .unwrap_or_else(|| panic!("{variable} is set by the component crate"))
        .into()
}

/// Writes the list of embedded fonts, which is empty without [`FONT_DIR`].
fn embed_fonts() {
    println!("cargo::rerun-if-env-changed={FONT_DIR}");
    let mut fonts = Vec::new();
    if let Some(directory) = env::var_os(FONT_DIR) {
        println!(
            "cargo::rerun-if-changed={}",
            Path::new(&directory).display()
        );
        fonts = std::fs::read_dir(&directory)
            .expect("the font directory is readable")
            .map(|entry| entry.expect("the font directory is readable").path())
            .collect();
        fonts.sort();
    }
    let list: String = fonts
        .iter()
        .map(|font| format!("include_bytes!({:?}),", font.display().to_string()))
        .collect();
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    std::fs::write(out.join("fonts.rs"), format!("&[{list}]")).expect("OUT_DIR is writable");
}
