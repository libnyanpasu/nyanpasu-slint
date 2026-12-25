use std::path::PathBuf;

use library::{PROJECT, WINDOWS, assemble};

#[path = "build/library.rs"]
mod library;

fn main() {
    let source = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let library = PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("library");
    // Slint registers the copies. Without these an edit would not make new ones.
    for path in ["build.rs", "build", "ui", "assets"] {
        println!("cargo::rerun-if-changed={path}");
    }
    // Dependents' build scripts read this as `DEP_NYANPASU_MATERIAL_PROJECT`
    // and map a library path to it.
    let ui = library.join("ui");
    println!("cargo::metadata=project={}", ui.join(PROJECT).display());

    let is_enabled = |feature: &str| {
        let variable = feature.to_uppercase().replace('-', "_");
        std::env::var_os(format!("CARGO_FEATURE_{variable}")).is_some()
    };
    if assemble(&source, &library, is_enabled).expect("the component library is copied") {
        let config = slint_build::CompilerConfiguration::new()
            .with_style("fluent".into())
            .with_edition((1, 19));
        slint_build::compile_with_config(ui.join(WINDOWS), config)
            .expect("the component library compiles");
    }
}
