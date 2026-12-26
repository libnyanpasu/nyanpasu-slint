//! Assembles the `.slint` library for a set of Cargo features.
//!
//! Cargo features only save the compiler work here: Slint already leaves an
//! unused component out of a window. A component whose feature is off is
//! replaced by a type whose name says what to enable.

use std::{
    collections::BTreeSet,
    fmt::Write as _,
    fs, io,
    path::{Path, PathBuf},
};

/// Files of windows, which only `windows.slint` names.
pub const WINDOWS: &str = "windows.slint";
pub const LIBRARY: &str = "lib.slint";
pub const PROJECT: &str = "slint-project.json";
/// What starts the part of [`LIBRARY`] and [`WINDOWS`] whose files are
/// features. The files before it are always there.
const FEATURES_MARKER: &str = "// Each file below is a Cargo feature of the same name.";
/// Components that share their name with an element of Slint. A stand-in would
/// lose to that element and compile, so without the feature the library does
/// not have the name at all.
pub const SLINT_ELEMENTS: [&str; 3] = ["Dialog", "RadioGroup", "Tooltip"];

/// Fills `library` with what the features that are `is_enabled` need, in the layout of
/// `source` because the files name each other and the icons by relative paths.
/// Returns whether there is a window to compile.
pub fn assemble(
    source: &Path,
    library: &Path,
    is_enabled: impl Fn(&str) -> bool,
) -> io::Result<bool> {
    let is_kept = |export: &Export| !export.is_feature || is_enabled(export.feature());
    let ui = source.join("ui");
    let exports = |file: &str| fs::read_to_string(ui.join(file)).map(|text| Exports::parse(&text));
    let (components, windows) = (exports(LIBRARY)?, exports(WINDOWS)?);

    let mut kept = BTreeSet::new();
    let mut keep = |path: PathBuf, content: &[u8]| {
        write_if_changed(&library.join(&path), content)?;
        kept.insert(path);
        io::Result::Ok(())
    };

    let mut library_file = String::new();
    let mut windows_file = String::new();
    for (exports, text) in [
        (&components, &mut library_file),
        (&windows, &mut windows_file),
    ] {
        for export in &exports.0 {
            let path = Path::new("ui").join(&export.file);
            if is_kept(export) {
                let _ = writeln!(text, "{}", export.line);
                keep(path.clone(), &fs::read(source.join(path))?)?;
            } else if std::ptr::eq(exports, &components) {
                text.push_str(&export.stand_ins(&fs::read_to_string(source.join(path))?));
            }
        }
    }
    let has_windows = windows
        .0
        .iter()
        .any(|export| export.is_feature && is_kept(export));

    keep(Path::new("ui").join(LIBRARY), library_file.as_bytes())?;
    if has_windows {
        keep(Path::new("ui").join(WINDOWS), windows_file.as_bytes())?;
    }
    keep(Path::new("ui").join(PROJECT), &fs::read(ui.join(PROJECT))?)?;
    // All of them: Slint only embeds the ones a window shows.
    for icon in fs::read_dir(source.join("assets/icons"))? {
        let icon = icon?;
        let path = Path::new("assets/icons").join(icon.file_name());
        keep(path, &fs::read(icon.path())?)?;
    }

    for directory in ["ui", "assets/icons"] {
        for file in fs::read_dir(library.join(directory))? {
            let file = file?;
            if !kept.contains(&Path::new(directory).join(file.file_name())) {
                fs::remove_file(file.path())?;
            }
        }
    }
    Ok(has_windows)
}

/// The `export { … } from "…";` lines of a file.
pub struct Exports(pub Vec<Export>);

pub struct Export {
    line: String,
    pub names: Vec<String>,
    pub file: String,
    /// Whether the feature named like the file decides if it is there.
    pub is_feature: bool,
}

impl Exports {
    pub fn parse(text: &str) -> Self {
        let (always, features) = text
            .split_once(FEATURES_MARKER)
            .expect("the file marks where its features start");
        let lines = |text: &str, is_feature: bool| {
            text.lines()
                .filter(|line| line.starts_with("export"))
                .map(|line| Export::parse(line, is_feature))
                .collect::<Vec<_>>()
        };
        let mut exports = lines(always, false);
        exports.extend(lines(features, true));
        Self(exports)
    }
}

impl Export {
    fn parse(line: &str, is_feature: bool) -> Self {
        let (names, file) = line
            .strip_prefix("export {")
            .and_then(|line| line.strip_suffix("\";"))
            .and_then(|line| line.split_once("} from \""))
            .unwrap_or_else(|| panic!("`{line}` is an export of one file on one line"));
        Self {
            line: line.to_owned(),
            names: names.split(',').map(|name| name.trim().into()).collect(),
            file: file.to_owned(),
            is_feature,
        }
    }

    pub fn feature(&self) -> &str {
        self.file.trim_end_matches(".slint")
    }

    /// What the names stand for while the feature is off. `source` is the file
    /// that declares them.
    fn stand_ins(&self, source: &str) -> String {
        let feature = self.feature();
        let mut text = String::new();
        // A component is an element and a global a namespace, and the error of
        // using one names the type only if the type is of the other sort.
        for (keyword, prefix, is_global) in
            [("struct", "needs", false), ("global", "global-needs", true)]
        {
            let names: Vec<_> = self
                .names
                .iter()
                .filter(|name| source.contains(&format!("export global {name} ")) == is_global)
                .filter(|name| !SLINT_ELEMENTS.contains(&name.as_str()))
                .collect();
            if names.is_empty() {
                continue;
            }
            let stand_in = format!("{prefix}-the-cargo-feature-{feature}-of-nyanpasu-material");
            let _ = writeln!(text, "{keyword} {stand_in} {{}}");
            for name in names {
                let _ = writeln!(text, "export {{ {stand_in} as {name} }}");
            }
        }
        text
    }
}

/// Leaves a file with the same content alone, so that dependents do not see a
/// change and compile again.
fn write_if_changed(path: &Path, content: &[u8]) -> io::Result<()> {
    if fs::read(path).is_ok_and(|old| old == content) {
        return Ok(());
    }
    fs::create_dir_all(path.parent().expect("the path has a directory"))?;
    fs::write(path, content)
}
