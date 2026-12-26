//! Holds the lists of components against each other, so that none is left out.

use std::{collections::BTreeSet, fs, path::Path};

use nyanpasu_material_compare::compare_file;
use serde_json::Value;

/// These are older than the comparison or have no web counterpart. Take the
/// older ones out as they get specimens.
const NOT_COMPARED: [&str; 6] = [
    "OverlaySurface",
    "PopupReveal",
    "Segmented",
    "StatusIcon",
    "StepMark",
    "ToggleTile",
];

fn read(path: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(root.join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// The components that `lib.slint` exports as features.
fn components() -> Vec<String> {
    let library = read("../nyanpasu-material/ui/lib.slint");
    let (_, features) = library
        .split_once("// Each file below is a Cargo feature")
        .unwrap();
    features
        .lines()
        .filter_map(|line| line.strip_prefix("export { ")?.split_once(" }"))
        .flat_map(|(names, _)| names.split(", ").map(str::to_owned))
        .collect()
}

fn specimens() -> Vec<Value> {
    let text = fs::read_to_string(compare_file("specimens.json")).unwrap();
    serde_json::from_str(&text).unwrap()
}

#[test]
fn every_component_has_a_specimen() {
    let window = read("ui/specimens.slint");
    let (shown, _) = window.split_once("// The rest is not on the web").unwrap();
    let components = components();
    assert!(components.iter().any(|name| name == "Switch"));
    for name in &components {
        let compared = shown.contains(&format!(" {name} {{"));
        let excused = NOT_COMPARED.contains(&name.as_str());
        assert!(compared != excused, "{name}: is it compared?");
    }
}

#[test]
fn every_picture_belongs_to_a_specimen() {
    let ids = specimens()
        .iter()
        .map(|specimen| specimen["id"].as_str().unwrap().to_owned())
        .collect::<BTreeSet<_>>();
    let pictures = fs::read_dir(compare_file("reference"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "png"))
        .map(|path| path.file_stem().unwrap().to_str().unwrap().to_owned())
        .collect::<BTreeSet<_>>();
    assert_eq!(ids, pictures);
}

#[test]
fn the_document_has_every_component_and_difference() {
    let document = read("../nyanpasu-material/docs/components.md");
    let words = document.split_whitespace().collect::<Vec<_>>().join(" ");
    for name in components() {
        assert!(words.contains(&format!("`{name}`")), "{name}");
    }
    for specimen in specimens() {
        for difference in specimen["differences"].as_array().into_iter().flatten() {
            let reason = difference["reason"].as_str().unwrap();
            assert!(words.contains(reason), "{reason}");
        }
    }
}
