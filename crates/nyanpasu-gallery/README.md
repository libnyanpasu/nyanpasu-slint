# nyanpasu-gallery

Every component of `nyanpasu-material` and `nyanpasu-slint` in its states, with the source that makes
it. The theme can be changed while it runs.

- On the web: <https://nyanpasu.org/nyanpasu-slint/>. A page has its own address, such as
  `…/#buttons`.
- As a program: `cargo run -p nyanpasu-gallery`

Both are the same `.slint` files. The browser draws with WebGL 2, as Linux does with OpenGL; Windows
and macOS render in software. The menu and toast windows are part of a page here, without the
keyboard, focus and placement they get from Rust in an application.

## Keep the gallery in sync

Every component addition or change in `nyanpasu-material` or `nyanpasu-slint` must update the
gallery in the same pull request:

- **New component**: add a `Specimen` demonstrating its states and `.slint` usage snippet to the
  matching page in `ui/pages/` (for `nyanpasu-material`, also add it to
  `crates/nyanpasu-material/ui/gallery.slint`). If a new page is needed, add an entry in
  `ui/catalog.slint` and a matching branch in `ui/app.slint`.
- **Changed component**: when adding or modifying variants, sizes, states, props, icons, or color
  roles, update the existing `Specimen` and its `code` snippet to reflect the change (and update
  `ui/pages/icons.slint` or `ui/pages/colors.slint` for new icons or tokens).

`cargo test -p nyanpasu-gallery` verifies both that every page renders in light and dark modes
(desktop and narrow widths) and that every exported component of `nyanpasu-material` and
`nyanpasu-slint`—as well as every icon in `Icons`—is shown in `ui/pages/`. With
`NYANPASU_MATERIAL_SNAPSHOT_DIR=<directory>` it keeps the rendered PNG images.

## The web page

`web/build.sh` writes it to `target/gallery`. It needs

- the target: `rustup target add wasm32-unknown-unknown`
- `wasm-bindgen` of the version in `Cargo.lock`
- [uv](https://docs.astral.sh/uv/) and the Noto Sans CJK fonts, from which it embeds the glyphs that
  the pages use: a browser offers a program no fonts

Any static server can show the result, such as `python3 -m http.server -d target/gallery`.

`.github/workflows/gallery.yml` builds the page for every pull request and deploys `main` to GitHub
Pages.

## License

GPL-3.0. The web page embeds parts of Noto Sans CJK, under the SIL Open Font License 1.1.
