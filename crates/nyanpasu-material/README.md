# nyanpasu-material

Material 3 Expressive Slint components, cascading menus, toasts and platform setup for small native
windows. The colors come from `nyanpasu-theme`.

| Item | What it is |
| --- | --- |
| `@nyanpasu-material` | The `.slint` library: `Button`, `IconButton`, `Segmented`, `ToggleTile`, `Progress`, `StatusShape`, `Icon` and the `Theme` global. |
| `WindowTheme`, `apply_theme!` | The colors of an `Appearance`, and what puts them into a component's `Theme`. |
| `menu::Menu` | A menu whose submenus open as windows beside their row, driven like a system menu. |
| `toast::Toast` | A short message at the bottom of the screen that never takes the focus. |
| `platform::select_overlay_backend()` | winit as the Slint platform of transparent, frameless windows. |
| `configure_fonts()` | The bundled Inter, and the CJK fallbacks of a language. |
| `Ripple` | Feature `ripple`: the patterned Material 3 Expressive ripple on every pressable surface. |
| `testing` | Feature `testing`: snapshots of windows without an OS window. |

## Use

```toml
[dependencies]
nyanpasu-material = { git = 'https://github.com/libnyanpasu/nyanpasu-slint', rev = '…' }

# Only for transparent windows on macOS. Cargo ignores a dependency's patches,
# so the application repeats the one in this workspace's Cargo.toml.
[patch.crates-io]
softbuffer = { git = 'https://github.com/libnyanpasu/softbuffer', rev = '6aec276d8b3a60eba555d620ac8e90df53a4f3ad' }
```

Map the library in the dependent's `build.rs`:

```rust
let project = std::env::var_os("DEP_NYANPASU_MATERIAL_PROJECT").unwrap();
let config = slint_build::CompilerConfiguration::new()
    .with_style("fluent".into())
    .with_edition((1, 19))
    .with_library_paths([("nyanpasu-material".into(), project.into())].into());
```

```slint
import { Button } from "@nyanpasu-material";
export { Theme, ThemeMode, Tokens } from "@nyanpasu-material";
```

Then, before the first window:

```rust
nyanpasu_material::platform::select_overlay_backend()?;
nyanpasu_material::configure_fonts("en");
let window = ui::MainWindow::new()?;
nyanpasu_material::apply_theme!(&window, ui, &WindowTheme::new(&appearance));
```

The `ripple` feature turns the ripple on for every component; without it a press tints the surface.
A surface of your own gets it from `StateLayer`, whose `pointer-event` takes the events of the
`TouchArea`. `cargo run -p nyanpasu-material --example gallery --features testing,ripple` shows it.

Menus and toasts place themselves, which Wayland does not allow; `platform::is_wayland` tells.

## License

GPL-3.0. The bundled Inter is under the SIL Open Font License, see `assets/Inter-OFL.txt`; the icons
are Google's Material Symbols, under Apache-2.0.
