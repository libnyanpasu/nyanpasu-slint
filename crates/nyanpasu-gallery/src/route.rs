//! Keeps the page on show in the address, `…/#buttons`, so a link opens it.

use crate::ui;

#[cfg(not(target_family = "wasm"))]
pub fn follow_address(_: &ui::App) {}

/// Opens the page the address names, now and when the visitor changes the
/// address, and names the pages opened from then on.
#[cfg(target_family = "wasm")]
pub fn follow_address(window: &ui::App) {
    use slint::ComponentHandle as _;
    use wasm_bindgen::{JsCast as _, closure::Closure};

    open_address(window);
    window.global::<ui::Catalog>().on_opened(|id| {
        if let Some(browser) = web_sys::window() {
            // Fails only in a sandboxed frame, where the address stays behind.
            let _ = browser.location().set_hash(&id);
        }
    });

    let weak = window.as_weak();
    let changed = Closure::<dyn Fn()>::new(move || {
        if let Some(window) = weak.upgrade() {
            open_address(&window);
        }
    });
    if let Some(browser) = web_sys::window() {
        browser.set_onhashchange(Some(changed.as_ref().unchecked_ref()));
    }
    // It listens as long as the page is open.
    changed.forget();
}

#[cfg(target_family = "wasm")]
fn open_address(window: &ui::App) {
    use slint::{ComponentHandle as _, Model as _};

    let hash = web_sys::window()
        .and_then(|browser| browser.location().hash().ok())
        .unwrap_or_default();
    let catalog = window.global::<ui::Catalog>();
    let page = catalog
        .get_pages()
        .iter()
        .position(|page| page.id == hash.trim_start_matches('#'));
    catalog.set_page(page.unwrap_or_default() as i32);
}
