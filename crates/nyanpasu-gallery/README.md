# nyanpasu-gallery

Every component of `nyanpasu-material` and `nyanpasu-slint` in its states, with the source that makes
it. The theme can be changed while it runs.

- On the web: <https://nyanpasu.org/nyanpasu-slint/>. A page has its own address, such as
  `…/#buttons`.
- As a program: `cargo run -p nyanpasu-gallery`

Both are the same `.slint` files. The browser draws with WebGL 2, as Linux does with OpenGL; Windows
and macOS render in software. The menu and toast windows are part of a page here, without the
keyboard, focus and placement they get from Rust in an application.

## Add a component

Put a `Specimen` with it on the page it belongs to, in `ui/pages/`. A new page also needs an entry in
`ui/catalog.slint` and its line, with the number of that entry, in `ui/app.slint`.

`cargo test -p nyanpasu-gallery` renders every page. With
`NYANPASU_MATERIAL_SNAPSHOT_DIR=<directory>` it keeps the images.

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
