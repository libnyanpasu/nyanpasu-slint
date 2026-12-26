# nyanpasu-material

Material 3 Expressive Slint components, cascading menus, toasts and platform setup for small native
windows. The colors come from `nyanpasu-theme`. [docs/design.md](docs/design.md) is the design guide of
native windows, and `nyanpasu-material-compare` holds the components against the web interface.

| Item | What it is |
| --- | --- |
| `@nyanpasu-material` | The `.slint` library: the components in [docs/components.md](docs/components.md), and the `Theme`, `Motion`, `Shape` and `Icons` globals. |
| `WindowTheme`, `apply_theme!` | The colors of an `Appearance`, and what puts them into a component's `Theme`. |
| `menu::Menu` | A menu whose submenus open as windows beside their row, driven like a system menu. |
| `toast::Toast` | A short message at the bottom of the screen that never takes the focus. |
| `platform::select_overlay_backend()` | winit as the Slint platform of transparent, frameless windows. `select_overlay_backend_with()` is for windows with text to write. |
| `configure_fonts()` | The CJK fallbacks of a language, and the bundled Inter with the feature `inter`. |
| `Ripple` | Feature `ripple`: the patterned Material 3 Expressive ripple on every pressable surface. |
| `testing` | Feature `testing`: snapshots of windows without an OS window. |

## Features

Each component is a feature named like its file in `ui/`, and enables the components it uses. The
default features are what the crate had before it had features. To choose:

```toml
nyanpasu-material = { git = '…', rev = '…', default-features = false, features = ['button', 'inter'] }
```

Using a component whose feature is off is an error that names it:

```text
error: 'needs-the-cargo-feature-button-of-nyanpasu-material' cannot be used as an element
```

| Feature | What it adds |
| --- | --- |
| `accordion`, `action-swap-text`, `alert`, `animated-tabs`, `app-bar`, `badge`, `bottom-navigation`, `breadcrumb`, `button`, `button-group`, `card`, `checkbox`, `chip`, `code-block`, `collapsible`, `copy-button`, `empty-state`, `field`, `floating-toolbar`, `glass-surface`, `highlight-text`, `input`, `item-group`, `kbd`, `material-shape`, `navigation-list`, `navigation-sidebar`, `notice-card`, `number-stepper`, `progress`, `radio-group`, `scroll-area`, `search-field`, `segmented`, `segmented-button`, `separator`, `sidebar`, `skeleton`, `slider`, `slider-sidebar`, `status-icon`, `step-mark`, `storage-bar`, `switch`, `text-marquee`, `toggle-tile` | The component, see [docs/components.md](docs/components.md). |
| `actions`, `expressive`, `inputs`, `navigation`, `overlays`, `surfaces` | The components of one group. |
| `menu`, `toast` | The module of that name and its windows. |
| `inter` | The bundled Inter. Without it text is in the system's font. |
| `ripple` | The ripple, see below. |
| `testing`, `gallery` | Render tests, and the window with every component. |
| `full` | Everything apart from `testing` and `gallery`. |

What this saves is compile time. Slint already leaves out the components a window does not use, and
the linker the windows an application does not open, so the size of the application only changes with
`inter`, by about 560 KB. Features add up over the whole build: another crate that enables one
enables it for you.

An application with one window, on 8 cores under Linux:

| Features | Its window | Compile this crate and the application | Release build |
| --- | --- | --- | --- |
| `switch` | a `Switch` | 2.5 s | 12.90 MB |
| `full` | a `Switch` | 5.9 s | 13.47 MB |
| `default`, `ripple` | a `Button` | 6.0 s | 12.58 MB |

The time is of a debug build whose other dependencies are compiled. The release build is stripped,
with `lto = true`, `opt-level = "s"` and `codegen-units = 1`; it takes 74 to 81 s with each, so
the choice hardly matters there.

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
// After `configure_fonts`: it also sets the font.
nyanpasu_material::apply_theme!(&window, ui, &WindowTheme::new(&appearance));
window
    .global::<ui::Theme>()
    .set_reduced_motion(nyanpasu_material::platform::prefers_reduced_motion());
```

On Windows `select_overlay_backend()` turns the IME off for the whole process, which saves memory and
threads. In a window with an `Input` or another field nobody could write Chinese or Japanese then, so
call this instead:

```rust
nyanpasu_material::platform::select_overlay_backend_with(BackendOptions { text_input: true })?;
```

The `ripple` feature turns the ripple on for every component; without it a press tints the surface.
A surface of your own gets it from `StateLayer`, whose `pointer-event` takes the events of the
`TouchArea`. `cargo run -p nyanpasu-material --example gallery --features gallery` shows it.
Whenever a component is added or changed, keep both `crates/nyanpasu-gallery` and
`ui/gallery.slint` in sync (see [`crates/nyanpasu-gallery/README.md`](../nyanpasu-gallery/README.md)).

Menus and toasts place themselves, which Wayland does not allow; `platform::is_wayland` tells.

## License

GPL-3.0. The bundled Inter is under the SIL Open Font License, see `assets/Inter-OFL.txt`; the icons
are Google's Material Symbols, under Apache-2.0.
