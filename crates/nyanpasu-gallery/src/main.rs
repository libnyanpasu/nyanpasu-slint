//! Shows the components of this workspace, as a program and as a web page.

mod look;
mod platform;
mod route;
#[cfg(test)]
mod tests;

mod ui {
    slint::include_modules!();
}

use slint::{ComponentHandle as _, PlatformError};

fn main() -> Result<(), PlatformError> {
    platform::select_backend()?;
    platform::configure_fonts();
    let window = new_window()?;
    window
        .global::<ui::Theme>()
        .set_reduced_motion(nyanpasu_material::platform::prefers_reduced_motion());
    route::follow_address(&window);
    // Not `run`: in the browser the event loop starts and returns at once, and
    // `run` would hide the window then. Slint keeps a shown window alive.
    window.show()?;
    slint::run_event_loop()
}

fn new_window() -> Result<ui::App, PlatformError> {
    let window = ui::App::new()?;
    look::connect(&window);
    let host = window.global::<ui::Host>();
    host.set_monospace_font(platform::monospace_font().into());
    host.set_wheel_lines(nyanpasu_slint::wheel_lines());
    host.set_wheel_chars(nyanpasu_slint::wheel_chars());
    Ok(window)
}
