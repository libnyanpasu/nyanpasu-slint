//! Assembles the `.slint` library for one feature after the other and uses it
//! like a dependent would.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

use library::{Export, Exports, LIBRARY, PROJECT, SLINT_ELEMENTS, WINDOWS, assemble};

#[path = "../build/library.rs"]
mod library;

fn source() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn components() -> Vec<Export> {
    let text = fs::read_to_string(source().join("ui").join(LIBRARY)).unwrap();
    let mut exports = Exports::parse(&text).0;
    exports.retain(|export| export.is_feature);
    exports
}

/// The features of `Cargo.toml` with what they enable.
fn features() -> BTreeMap<String, Vec<String>> {
    let manifest: toml::Table = fs::read_to_string(source().join("Cargo.toml"))
        .unwrap()
        .parse()
        .unwrap();
    manifest["features"].clone().try_into().unwrap()
}

/// `feature` and everything it enables.
fn closure(features: &BTreeMap<String, Vec<String>>, feature: &str) -> BTreeSet<String> {
    let mut enabled = BTreeSet::new();
    let mut pending = vec![feature.to_owned()];
    while let Some(feature) = pending.pop() {
        if let Some(enables) = features.get(&feature)
            && enabled.insert(feature)
        {
            pending.extend(enables.iter().cloned());
        }
    }
    enabled
}

/// A library with the features in `enabled`, in a directory of its own.
struct Library {
    directory: PathBuf,
}

impl Library {
    fn new(name: &str, enabled: &BTreeSet<String>) -> Self {
        let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        assemble(source(), &directory.join("library"), |feature| {
            enabled.contains(feature)
        })
        .unwrap();
        Self { directory }
    }

    /// Compiles a dependent's file and returns the errors.
    fn compile(&self, slint: &str) -> Vec<String> {
        let input = self.directory.join("window.slint");
        fs::write(&input, slint).unwrap();
        let project = self.directory.join("library/ui").join(PROJECT);
        let config = slint_build::CompilerConfiguration::new()
            .with_style("fluent".into())
            .with_edition((1, 19))
            .with_library_paths([("nyanpasu-material".into(), project)].into());
        match slint_build::compile_with_output_path(
            &input,
            self.directory.join("window.rs"),
            config,
        ) {
            Ok(_) => Vec::new(),
            Err(slint_build::CompileError::CompileError(errors)) => errors,
            Err(error) => panic!("{error}"),
        }
    }
}

/// A window that shows the component `name`.
fn window(name: &str) -> String {
    format!(
        "import {{ {name} }} from \"@nyanpasu-material\";\n\
         export component Main inherits Window {{ {name} {{ }} }}\n"
    )
}

/// The globals among the exports of a file: they are namespaces, not elements.
fn is_global(export: &Export, name: &str) -> bool {
    fs::read_to_string(source().join("ui").join(&export.file))
        .unwrap()
        .contains(&format!("export global {name} "))
}

#[test]
fn each_component_works_with_only_its_own_feature() {
    let features = features();
    for export in components() {
        let feature = export.feature();
        assert!(features.contains_key(feature), "{feature} is a feature");
        let library = Library::new(&format!("only-{feature}"), &closure(&features, feature));
        for name in export.names.iter().filter(|name| !is_global(&export, name)) {
            assert_eq!(library.compile(&window(name)), [""; 0], "{name}");
        }
    }
}

#[test]
fn each_window_works_with_only_its_own_feature() {
    let features = features();
    for (feature, window) in [("menu", "MenuWindow"), ("toast", "ToastWindow")] {
        let library = Library::new(&format!("window-{feature}"), &closure(&features, feature));
        let slint = format!("export {{ {window} }} from \"library/ui/{WINDOWS}\";\n");
        assert_eq!(library.compile(&slint), [""; 0], "{window}");
    }
}

#[test]
fn a_component_without_its_feature_names_the_feature() {
    let library = Library::new("nothing", &BTreeSet::new());
    // The types stay, so what fails is the component that says why.
    assert_eq!(
        library.compile(
            "import { ButtonKind } from \"@nyanpasu-material\";\n\
             export component Main inherits Window { in property <ButtonKind> kind; }\n"
        ),
        [""; 0]
    );
    for export in components() {
        let feature = export.feature();
        for name in &export.names {
            let (slint, expected) = if SLINT_ELEMENTS.contains(&name.as_str()) {
                (window(name), format!("No exported type called '{name}'"))
            } else if is_global(&export, name) {
                (
                    format!(
                        "import {{ {name} }} from \"@nyanpasu-material\";\n\
                         export component Main inherits Window {{ width: {name}.any; }}\n"
                    ),
                    format!("'global-needs-the-cargo-feature-{feature}-of-nyanpasu-material'"),
                )
            } else {
                (
                    window(name),
                    format!(
                        "'needs-the-cargo-feature-{feature}-of-nyanpasu-material' \
                         cannot be used as an element"
                    ),
                )
            };
            let errors = library.compile(&slint);
            assert!(
                errors.iter().any(|error| error.contains(&expected)),
                "{name}: {errors:?}"
            );
        }
    }
}

/// A component with the name of one of Slint's elements needs an entry in
/// [`SLINT_ELEMENTS`]: a stand-in for it would lose to the element.
#[test]
fn only_the_listed_components_share_a_name_with_slint() {
    let library = Library::new("names", &BTreeSet::new());
    for export in components() {
        for name in &export.names {
            let errors = library.compile(&format!(
                "export component Main inherits Window {{ {name} {{ }} }}\n"
            ));
            let is_free = errors
                .iter()
                .any(|error| error.contains(&format!("Unknown element '{name}'")));
            assert_eq!(is_free, !SLINT_ELEMENTS.contains(&name.as_str()), "{name}");
        }
    }
}

#[test]
fn the_full_feature_has_every_component() {
    let features = features();
    let full = closure(&features, "full");
    for export in components() {
        assert!(
            full.contains(export.feature()),
            "{} is in no group",
            export.feature()
        );
    }
}

/// `surface` means another color here than on the web, so the components stay
/// away from it and its siblings.
#[test]
fn the_components_use_the_names_of_the_web_for_colors() {
    for file in fs::read_dir(source().join("ui")).unwrap() {
        let path = file.unwrap().path();
        let text = fs::read_to_string(&path).unwrap();
        for word in text.split(|c: char| !(c.is_alphanumeric() || "-_.".contains(c))) {
            assert!(
                !["surface", "surface-low", "surface-highest"]
                    .iter()
                    .any(|old| word.ends_with(&format!("colors.{old}"))),
                "{word} in {}",
                path.display()
            );
        }
    }
}
