use slint::{ComponentHandle as _, PlatformError};

use crate::{WindowTheme, apply_theme, ui};

/// A window with every component of the library.
pub struct Gallery(ui::Gallery);

impl Gallery {
    pub fn new(theme: &WindowTheme) -> Result<Self, PlatformError> {
        let window = ui::Gallery::new()?;
        apply_theme!(&window, ui, theme);
        Ok(Self(window))
    }

    pub fn window(&self) -> &slint::Window {
        self.0.window()
    }

    pub fn run(&self) -> Result<(), PlatformError> {
        self.0.run()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Appearance, AppearanceMode,
        testing::{Snapshot, install_headless_platform},
    };

    #[test]
    fn it_renders_in_both_modes_and_scales() {
        install_headless_platform();
        for (mode, name) in [
            (AppearanceMode::Light, "light"),
            (AppearanceMode::Dark, "dark"),
        ] {
            let theme = WindowTheme::new(&Appearance {
                mode,
                ..Default::default()
            });
            let gallery = Gallery::new(&theme).unwrap();
            for scale in [1.0, 1.5, 2.0] {
                Snapshot::take(gallery.window(), (560.0, 4000.0), scale)
                    .save(&format!("gallery-{name}-{scale}"));
            }
        }
    }
}
