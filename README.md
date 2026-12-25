# nyanpasu-slint

The design crates of [Clash Nyanpasu](https://github.com/libnyanpasu/clash-nyanpasu), its Windows
installer and other projects.

| Crate | What it is | License |
| --- | --- | --- |
| [`nyanpasu-slint`](crates/nyanpasu-slint) | **Fluent** Slint components, `LogView`, window helpers and the headless test platform | GPL-3.0 |

## Use

Name the crate; Cargo finds it in the workspace. Take every crate from the same `rev`.

```toml
[dependencies]
nyanpasu-slint = { git = 'https://github.com/libnyanpasu/nyanpasu-slint', rev = '…' }
```

The crate has more to set up; see its README.

Slint's internal crates only stay compatible within a release, so this workspace and its dependents
pin `slint`, `i-slint-backend-winit` and `slint-build` to the same exact version, currently
`=1.19.0`. Move them together.

## Develop

```sh
cargo test --workspace --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
```
