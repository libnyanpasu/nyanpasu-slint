# nyanpasu-slint

The design crates of [Clash Nyanpasu](https://github.com/libnyanpasu/clash-nyanpasu), its Windows
installer and other projects: colors, themes and Slint components.

| Crate | What it is | License |
| --- | --- | --- |
| [`nyanpasu-color`](crates/nyanpasu-color) | Port of Material Color Utilities: HCT, dynamic color schemes, source colors | Apache-2.0 |
| [`nyanpasu-theme`](crates/nyanpasu-theme) | A theme from a source color: the Material schemes of both modes and syntax colors | GPL-3.0 |
| [`nyanpasu-slint`](crates/nyanpasu-slint) | **Fluent** Slint components, `LogView`, window helpers and the headless test platform | GPL-3.0 |

`nyanpasu-color` and `nyanpasu-theme` do not depend on Slint.

## Use

Name the crate; Cargo finds it in the workspace. Take every crate from the same `rev`.

```toml
[dependencies]
nyanpasu-theme = { git = 'https://github.com/libnyanpasu/nyanpasu-slint', rev = '…' }
```

`nyanpasu-slint` has more to set up; see its README.

Slint's internal crates only stay compatible within a release, so this workspace and its dependents
pin `slint`, `i-slint-backend-winit` and `slint-build` to the same exact version, currently
`=1.19.0`. Move them together.

## Develop

```sh
cargo test --workspace --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

The color tests compare with vectors from the official `@material/material-color-utilities`.
[`oracle/`](oracle) writes them, and CI checks that they are current:

```sh
cd oracle
pnpm install
pnpm run generate
```
