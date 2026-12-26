# nyanpasu-slint

The design crates of [Clash Nyanpasu](https://github.com/libnyanpasu/clash-nyanpasu), its Windows
installer and other projects: colors, themes and Slint components.

| Crate | What it is | License |
| --- | --- | --- |
| [`nyanpasu-color`](crates/nyanpasu-color) | Port of Material Color Utilities: HCT, dynamic color schemes, source colors | Apache-2.0 |
| [`nyanpasu-theme`](crates/nyanpasu-theme) | A theme from a source color: the Material schemes of both modes and syntax colors | GPL-3.0 |
| [`nyanpasu-slint`](crates/nyanpasu-slint) | **Fluent** Slint components, `LogView`, window helpers and the headless test platform | GPL-3.0 |
| [`nyanpasu-material`](crates/nyanpasu-material) | **Material 3 Expressive** Slint components, cascading menus, toasts and overlay windows | GPL-3.0 |
| [`nyanpasu-gallery`](crates/nyanpasu-gallery) | Shows the components, as a program and as a [web page](https://nyanpasu.org/nyanpasu-slint/) | GPL-3.0 |

`nyanpasu-color` and `nyanpasu-theme` do not depend on Slint. The two component crates do not need
each other: `nyanpasu-material` uses `nyanpasu-slint` only for its render tests.

## Use

Name the crate; Cargo finds it in the workspace. Take every crate from the same `rev`.

```toml
[dependencies]
nyanpasu-theme = { git = 'https://github.com/libnyanpasu/nyanpasu-slint', rev = '…' }
```

The component crates have more to set up; see their READMEs.

Slint's internal crates only stay compatible within a release, so this workspace and its dependents
pin `slint`, `i-slint-backend-winit` and `slint-build` to the same exact version, currently
`=1.19.0`. Move them together.

## Develop

```sh
cargo test --workspace --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

`NYANPASU_MATERIAL_SNAPSHOT_DIR=<directory>` keeps what the render tests of `nyanpasu-material` draw, and
`cargo run -p nyanpasu-material --example gallery --features gallery` opens its components in a
window. [`compare/`](compare) has pictures of the web interface, and `nyanpasu-material-compare` tests
the components against them.

`cargo run -p nyanpasu-gallery` opens the gallery of both component crates. Every component
addition or change—including new variants, states, icons, or color roles—must update
[`nyanpasu-gallery`](crates/nyanpasu-gallery) (and `crates/nyanpasu-material/ui/gallery.slint` for
Material components) in the same change. Its [README](crates/nyanpasu-gallery/README.md) tells how
to update pages and how the web page is built.

The color tests compare with vectors from the official `@material/material-color-utilities`.
[`oracle/`](oracle) writes them, and CI checks that they are current:

```sh
cd oracle
pnpm install
pnpm run generate
```
