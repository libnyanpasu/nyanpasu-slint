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
