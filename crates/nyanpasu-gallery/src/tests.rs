use std::{collections::BTreeSet, fs, path::Path};

use nyanpasu_material::testing::{Snapshot, install_headless_platform};
use slint::{ComponentHandle as _, Model as _};

use crate::{new_window, ui};

/// The sizes the gallery is made for: a desktop window and a phone.
const SIZES: [(&str, (f32, f32)); 2] = [("wide", (1120.0, 780.0)), ("narrow", (390.0, 760.0))];

/// One test, as a process has one platform and the clock belongs to it.
#[test]
fn every_page_shows_its_specimens_in_both_modes() {
    let clock = install_headless_platform();
    let window = new_window().unwrap();
    let look = window.global::<ui::Look>();
    let catalog = window.global::<ui::Catalog>();

    for (mode, name) in [
        (ui::ThemeMode::Light, "light"),
        (ui::ThemeMode::Dark, "dark"),
    ] {
        look.set_mode(mode);
        look.invoke_apply();
        for (index, page) in catalog.get_pages().iter().enumerate() {
            catalog.invoke_open(index as i32);
            // The mode does not change the layout.
            let sizes = if name == "light" {
                &SIZES[..]
            } else {
                &SIZES[..1]
            };
            for &(size_name, size) in sizes {
                // Past the animations of the change.
                clock.set(clock.get() + std::time::Duration::from_secs(1));
                slint::platform::update_timers_and_animations();
                let snapshot = Snapshot::take(window.window(), size, 1.0);
                snapshot.save(&format!("gallery-{}-{size_name}-{name}", page.id));

                // The surface, left of the page's text and below its top edge.
                let left = if size_name == "wide" { 232.0 } else { 0.0 };
                let background = snapshot.at(left + 4.0, 70.0);
                assert_eq!(
                    background.r > 128,
                    mode == ui::ThemeMode::Light,
                    "{} is {name}",
                    page.id
                );
                let title = snapshot.marks((left + 8.0, size.0 - 20.0), (60.0, 130.0), background);
                assert!(title > 200, "{} has a title at {size_name}", page.id);
                let body = snapshot.marks((left + 8.0, size.0 - 20.0), (260.0, 700.0), background);
                assert!(body > 500, "{} has specimens at {size_name}", page.id);
            }
        }
    }
}

/// Every component exported by `nyanpasu-material` and `nyanpasu-slint` must
/// appear in at least one gallery page, so new components stay in sync.
#[test]
fn every_exported_component_is_shown_in_the_gallery() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let material_lib = fs::read_to_string(crate_dir.join("../nyanpasu-material/ui/lib.slint"))
        .expect("read nyanpasu-material/ui/lib.slint");
    let fluent_lib = fs::read_to_string(crate_dir.join("../nyanpasu-slint/ui/lib.slint"))
        .expect("read nyanpasu-slint/ui/lib.slint");

    let mut expected = BTreeSet::new();
    for line in material_lib.lines() {
        let trimmed = line.trim();
        let Some(rest) = trimmed.strip_prefix("export {") else {
            continue;
        };
        let Some((names, source)) = rest.split_once("} from ") else {
            continue;
        };
        if source.contains("types.slint")
            || source.contains("theme.slint")
            || source.contains("icon.slint")
        {
            continue;
        }
        for name in names.split(',') {
            let name = name.trim();
            if !name.is_empty() {
                expected.insert(name.to_owned());
            }
        }
    }
    for line in fluent_lib.lines() {
        let trimmed = line.trim();
        let Some(rest) = trimmed.strip_prefix("export {") else {
            continue;
        };
        let Some((names, _)) = rest.split_once("} from ") else {
            continue;
        };
        for name in names.split(',') {
            let name = name.trim();
            // `WheelSteps` is the internal scrolling helper of `LogView`.
            if !name.is_empty() && name != "WheelSteps" {
                expected.insert(name.to_owned());
            }
        }
    }

    let mut shown = BTreeSet::new();
    let pages_dir = crate_dir.join("ui/pages");
    for entry in fs::read_dir(&pages_dir).expect("read ui/pages") {
        let path = entry.expect("dir entry").path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("slint") {
            continue;
        }
        let text = fs::read_to_string(&path).expect("read page");
        for (original, local) in imported_names(&text) {
            if original == "Fluent" {
                if text.contains("Fluent.") {
                    shown.insert(original);
                }
            } else if text.contains(&format!("{local} {{")) {
                shown.insert(original);
            }
        }
    }

    let missing: Vec<_> = expected.difference(&shown).cloned().collect();
    assert!(
        missing.is_empty(),
        "components missing from nyanpasu-gallery/ui/pages/: {missing:?}"
    );
}

/// Every icon in `Icons` must appear on the Icons gallery page.
#[test]
fn every_icon_is_shown_on_the_icons_page() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let icon_slint = fs::read_to_string(crate_dir.join("../nyanpasu-material/ui/icon.slint"))
        .expect("read icon.slint");
    let icons_page =
        fs::read_to_string(crate_dir.join("ui/pages/icons.slint")).expect("read icons.slint");

    let mut in_icons = false;
    let mut missing = Vec::new();
    for line in icon_slint.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("export global Icons") {
            in_icons = true;
            continue;
        }
        if in_icons && trimmed == "}" {
            break;
        }
        if in_icons
            && let Some(rest) = trimmed.strip_prefix("out property <image> ")
            && let Some((name, _)) = rest.split_once(':')
        {
            let name = name.trim();
            if !icons_page.contains(&format!("Icons.{name}")) {
                missing.push(name.to_owned());
            }
        }
    }
    assert!(
        missing.is_empty(),
        "icons missing from nyanpasu-gallery/ui/pages/icons.slint: {missing:?}"
    );
}

/// Extracts `(exported_name, local_name)` pairs from `import { ... } from ...;` blocks.
fn imported_names(source: &str) -> Vec<(String, String)> {
    let mut result = Vec::new();
    let mut rest = source;
    while let Some(start) = rest.find("import {") {
        rest = &rest[start + "import {".len()..];
        let Some(end) = rest.find('}') else {
            break;
        };
        let list = &rest[..end];
        rest = &rest[end + 1..];
        for item in list.split(',') {
            let item = item.trim();
            if item.is_empty() {
                continue;
            }
            if let Some((orig, alias)) = item.split_once(" as ") {
                result.push((orig.trim().to_owned(), alias.trim().to_owned()));
            } else {
                result.push((item.to_owned(), item.to_owned()));
            }
        }
    }
    result
}
