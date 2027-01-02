//! The Slint platform of the small native windows, and what winit does not
//! offer them.

use std::{cell::Cell, sync::OnceLock};

use i_slint_backend_winit::{
    Backend,
    winit::{dpi::PhysicalPosition, window::WindowAttributes},
};
use serde::{Deserialize, Serialize};
use slint::PlatformError;

use crate::placement::{Point, Rect};

/// The default renderer when [`RendererPreference::Auto`] is chosen and
/// `SLINT_BACKEND` does not name one. Windows and macOS default to software
/// (low memory, per-pixel alpha via softbuffer); Linux defaults to FemtoVG
/// OpenGL because softbuffer 0.4 has no alpha there.
const AUTO_RENDERER: &str = if cfg!(any(windows, target_os = "macos")) {
    "software"
} else {
    "femtovg"
};

/// Which Slint renderer to use for overlay windows.
///
/// The renderer is chosen once per process when [`select_overlay_backend_with`]
/// runs; switching between [`Self::Software`] and [`Self::Wgpu`] takes effect
/// on the next process launch. `SLINT_BACKEND=winit-<name>` always takes
/// precedence over this preference.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RendererPreference {
    /// Platform default: software on Windows and macOS, FemtoVG on Linux.
    #[default]
    Auto,
    /// Pure CPU software renderer (lowest memory footprint, no GPU driver).
    Software,
    /// Hardware-accelerated FemtoVG over WGPU (Metal / DX12 / Vulkan), enabling
    /// GPU `backdrop-blur`, scale transforms, and offscreen opacity compositing.
    /// Falls back to [`AUTO_RENDERER`] if the `renderer-wgpu` feature is off.
    Wgpu,
}

/// The renderer active for the current process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveRenderer {
    Software,
    Wgpu,
    FemtoVgGl,
}

static ACTIVE_RENDERER: OnceLock<ActiveRenderer> = OnceLock::new();

/// Returns the renderer active for the current process. Defaults to
/// [`ActiveRenderer::Software`] in headless test runs where
/// [`select_overlay_backend_with`] was not called.
#[must_use]
pub fn active_renderer() -> ActiveRenderer {
    ACTIVE_RENDERER
        .get()
        .copied()
        .unwrap_or(ActiveRenderer::Software)
}

/// Whether the active renderer is GPU-accelerated (WGPU or FemtoVG OpenGL) and
/// therefore supports `backdrop-blur`, scale transforms, and offscreen opacity.
#[must_use]
pub fn is_gpu_renderer() -> bool {
    !matches!(active_renderer(), ActiveRenderer::Software)
}

/// What a window is to the window manager.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum WindowRole {
    #[default]
    Normal,
    Menu,
    /// Never takes the focus.
    Notification,
}

thread_local! {
    /// The role of the window being created. Slint applies the backend's
    /// attributes hook to every window alike, and calls it on this thread
    /// while the component is created.
    static CREATING: Cell<WindowRole> = const { Cell::new(WindowRole::Normal) };
}

/// Creates a window in `create` that the window manager treats as `role`.
/// `create` has to touch the component's `window()`, which Slint creates on
/// first use.
pub fn with_window_role<T>(role: WindowRole, create: impl FnOnce() -> T) -> T {
    let previous = CREATING.replace(role);
    let created = create();
    CREATING.set(previous);
    created
}

/// What the windows of the process need that costs resources.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct BackendOptions {
    /// Text to write, also in languages that take an IME.
    pub text_input: bool,
    /// Preferred Slint renderer (`Software` vs `Wgpu`).
    pub renderer: RendererPreference,
}

/// Makes winit the process's Slint platform for transparent, frameless windows
/// that stay out of the task bar. On Windows it also disables the IME for the
/// whole process, which only works before the first window exists: with an
/// `Input` or another field, call [`select_overlay_backend_with`] instead. Call
/// it once, on the main thread, before the first window is created.
pub fn select_overlay_backend() -> Result<(), PlatformError> {
    select_overlay_backend_with(BackendOptions::default())
}

/// [`select_overlay_backend`] for windows that need more.
pub fn select_overlay_backend_with(options: BackendOptions) -> Result<(), PlatformError> {
    #[cfg(windows)]
    if !options.text_input {
        disable_ime();
    }

    let chosen = resolve_renderer_name(options.renderer);
    let active = classify_renderer(&chosen);
    let _ = ACTIVE_RENDERER.set(active);

    let builder = Backend::builder()
        .with_renderer_name(chosen)
        .with_window_attributes_hook(overlay_attributes);
    #[cfg(target_os = "macos")]
    let builder = builder.with_event_loop_builder(accessory_event_loop());
    slint::platform::set_platform(Box::new(builder.build()?))
        .map_err(|error| PlatformError::from(error.to_string()))
}

#[cfg(windows)]
fn disable_ime() {
    // SAFETY: no precondition. Disabling IME for every thread of the process
    // (`u32::MAX`) keeps the text services framework, its threads and its
    // memory out of windows without text input. The result is ignored: if it
    // fails, the windows only cost those resources and still work.
    unsafe {
        windows_sys::Win32::UI::Input::Ime::ImmDisableIME(u32::MAX);
    }
}

/// The renderer `SLINT_BACKEND=winit-<renderer>` names, read the way Slint's
/// backend selector reads it, or the renderer chosen by `preference`.
fn resolve_renderer_name(preference: RendererPreference) -> String {
    if let Some(env_renderer) = std::env::var("SLINT_BACKEND")
        .ok()
        .and_then(|backend| backend.strip_prefix("winit-").map(str::to_owned))
    {
        return env_renderer;
    }
    match preference {
        RendererPreference::Auto => AUTO_RENDERER.to_owned(),
        RendererPreference::Software => "software".to_owned(),
        RendererPreference::Wgpu => {
            if cfg!(feature = "renderer-wgpu") {
                "femtovg-wgpu".to_owned()
            } else {
                AUTO_RENDERER.to_owned()
            }
        }
    }
}

fn classify_renderer(name: &str) -> ActiveRenderer {
    match name {
        "software" | "sw" => ActiveRenderer::Software,
        "femtovg-wgpu" => ActiveRenderer::Wgpu,
        _ => ActiveRenderer::FemtoVgGl,
    }
}

fn overlay_attributes(attributes: WindowAttributes) -> WindowAttributes {
    let role = CREATING.get();
    let attributes = attributes.with_active(role != WindowRole::Notification);
    #[cfg(windows)]
    let attributes = {
        use i_slint_backend_winit::winit::platform::windows::WindowAttributesExtWindows as _;
        // Drag and drop would initialize OLE, which starts a COM worker thread.
        attributes.with_skip_taskbar(true).with_drag_and_drop(false)
    };
    #[cfg(all(unix, not(target_os = "macos")))]
    let attributes = {
        use i_slint_backend_winit::winit::platform::x11::{
            WindowAttributesExtX11 as _, WindowType,
        };
        match role {
            WindowRole::Normal => attributes,
            WindowRole::Menu => attributes.with_x11_window_type(vec![WindowType::PopupMenu]),
            WindowRole::Notification => {
                attributes.with_x11_window_type(vec![WindowType::Notification])
            }
        }
    };
    attributes
}

/// Keeps the process out of the Dock and the application switcher.
#[cfg(target_os = "macos")]
fn accessory_event_loop() -> i_slint_backend_winit::EventLoopBuilder {
    use i_slint_backend_winit::winit::{
        event_loop::EventLoop,
        platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS as _},
    };

    let mut builder = EventLoop::with_user_event();
    builder
        .with_activation_policy(ActivationPolicy::Accessory)
        // Starting the process must not take the focus; `activate` does when a
        // menu opens.
        .with_activate_ignoring_other_apps(false);
    builder
}

/// Whether the user turned transparency effects off in the system's settings,
/// for `Theme.reduced-transparency`. `false` where the system does not tell.
#[must_use]
pub fn prefers_reduced_transparency() -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Registry::{
            HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW,
        };

        // `Software\Microsoft\Windows\CurrentVersion\Themes\Personalize\0`
        const SUBKEY: &[u16] = &[
            b'S' as u16,
            b'o' as u16,
            b'f' as u16,
            b't' as u16,
            b'w' as u16,
            b'a' as u16,
            b'r' as u16,
            b'e' as u16,
            b'\\' as u16,
            b'M' as u16,
            b'i' as u16,
            b'c' as u16,
            b'r' as u16,
            b'o' as u16,
            b's' as u16,
            b'o' as u16,
            b'f' as u16,
            b't' as u16,
            b'\\' as u16,
            b'W' as u16,
            b'i' as u16,
            b'n' as u16,
            b'd' as u16,
            b'o' as u16,
            b'w' as u16,
            b's' as u16,
            b'\\' as u16,
            b'C' as u16,
            b'u' as u16,
            b'r' as u16,
            b'r' as u16,
            b'e' as u16,
            b'n' as u16,
            b't' as u16,
            b'V' as u16,
            b'e' as u16,
            b'r' as u16,
            b's' as u16,
            b'i' as u16,
            b'o' as u16,
            b'n' as u16,
            b'\\' as u16,
            b'T' as u16,
            b'h' as u16,
            b'e' as u16,
            b'm' as u16,
            b'e' as u16,
            b's' as u16,
            b'\\' as u16,
            b'P' as u16,
            b'e' as u16,
            b'r' as u16,
            b's' as u16,
            b'o' as u16,
            b'n' as u16,
            b'a' as u16,
            b'l' as u16,
            b'i' as u16,
            b'z' as u16,
            b'e' as u16,
            0,
        ];
        // `EnableTransparency\0`
        const VALUE: &[u16] = &[
            b'E' as u16,
            b'n' as u16,
            b'a' as u16,
            b'b' as u16,
            b'l' as u16,
            b'e' as u16,
            b'T' as u16,
            b'r' as u16,
            b'a' as u16,
            b'n' as u16,
            b's' as u16,
            b'p' as u16,
            b'a' as u16,
            b'r' as u16,
            b'e' as u16,
            b'n' as u16,
            b'c' as u16,
            b'y' as u16,
            0,
        ];

        let mut enabled: u32 = 1;
        let mut size: u32 = size_of::<u32>() as u32;
        // SAFETY: `SUBKEY` and `VALUE` are null-terminated UTF-16 strings and
        // `enabled` holds 4 bytes as described by `size`.
        let status = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                SUBKEY.as_ptr(),
                VALUE.as_ptr(),
                RRF_RT_REG_DWORD,
                std::ptr::null_mut(),
                (&raw mut enabled).cast(),
                &raw mut size,
            )
        };
        status == 0 && enabled == 0
    }
    #[cfg(target_os = "macos")]
    {
        objc2_app_kit::NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceTransparency()
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        false
    }
}

/// Result of attempting to apply OS-native frosted glass to an overlay window.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct GlassOutcome {
    /// Whether the OS compositor is actively blurring behind the window.
    pub active: bool,
    /// When `Some(radius)`, the OS compositor clips the backdrop to `radius`
    /// logical pixels (for example `8.0` for Windows 11 `DWMWCP_ROUND`), so
    /// Slint's outer surface should clamp its corner radius to match.
    pub corner_radius_override: Option<f32>,
}

/// Applies OS-native frosted glass to a frameless transparent overlay window
/// and removes unwanted OS borders (such as Windows 11's 1px DWM border).
///
/// - **Windows 11**: clears `DWMWA_BORDER_COLOR` (`DWMWA_COLOR_NONE`), syncs
///   `DWMWA_USE_IMMERSIVE_DARK_MODE`, sets `DWMWCP_ROUND` (8px), and requests
///   `DWMSBT_TRANSIENTWINDOW` (Acrylic). When Acrylic succeeds, returns
///   `corner_radius_override: Some(8.0)` so Slint aligns its surface corners
///   with DWM's 8px clip and avoids blurred corner ears.
/// - **macOS**: installs an `NSVisualEffectView` (`BehindWindow`, `Active`,
///   `HUDWindow`) clipped to `corner_radius` behind the window's content view,
///   supporting arbitrary M3E corner radii (including pills).
/// - **Linux**: returns [`GlassOutcome::default()`] (compositor-managed).
///
/// Respects [`prefers_reduced_transparency`]: when reduced transparency is on,
/// native glass is disabled and [`GlassOutcome::default()`] is returned.
pub fn apply_window_glass(
    window: &i_slint_backend_winit::winit::window::Window,
    dark: bool,
    corner_radius: f32,
) -> GlassOutcome {
    let reduced = prefers_reduced_transparency();

    #[cfg(windows)]
    {
        let _ = corner_radius;
        apply_windows_glass(window, dark, reduced)
    }

    #[cfg(target_os = "macos")]
    {
        apply_macos_glass(window, dark, corner_radius, reduced)
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = (window, dark, corner_radius, reduced);
        GlassOutcome::default()
    }
}

#[cfg(windows)]
fn apply_windows_glass(
    window: &i_slint_backend_winit::winit::window::Window,
    dark: bool,
    reduced: bool,
) -> GlassOutcome {
    use windows_sys::Win32::Graphics::Dwm::{
        DWMSBT_NONE, DWMSBT_TRANSIENTWINDOW, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE,
        DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE,
        DWMWCP_ROUND, DwmSetWindowAttribute,
    };

    let Some(hwnd) = windows_handle(window) else {
        return GlassOutcome::default();
    };

    // Always strip the 1px DWM window border so it never doubles up with
    // Slint's hairline surface border.
    let no_border = DWMWA_COLOR_NONE;
    let dark_mode: windows_sys::core::BOOL = i32::from(dark);
    let round = DWMWCP_ROUND;
    let backdrop = if reduced {
        DWMSBT_NONE
    } else {
        DWMSBT_TRANSIENTWINDOW
    };

    // SAFETY: `hwnd` belongs to the live winit window and each attribute value
    // matches the Win32 `DwmSetWindowAttribute` expected size and type.
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR as u32,
            (&raw const no_border).cast(),
            size_of_val(&no_border) as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            (&raw const dark_mode).cast(),
            size_of_val(&dark_mode) as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            (&raw const round).cast(),
            size_of_val(&round) as u32,
        );
        let hr = DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE as u32,
            (&raw const backdrop).cast(),
            size_of_val(&backdrop) as u32,
        );
        if !reduced && hr == 0 {
            return GlassOutcome {
                active: true,
                corner_radius_override: Some(8.0),
            };
        }
    }

    GlassOutcome::default()
}

#[cfg(target_os = "macos")]
fn apply_macos_glass(
    window: &i_slint_backend_winit::winit::window::Window,
    dark: bool,
    corner_radius: f32,
    reduced: bool,
) -> GlassOutcome {
    use i_slint_backend_winit::winit::raw_window_handle::{HasWindowHandle as _, RawWindowHandle};
    use objc2::{MainThreadMarker, MainThreadOnly as _, rc::Retained};
    use objc2_app_kit::{
        NSAppearance, NSAppearanceCustomization as _, NSAppearanceNameAqua,
        NSAppearanceNameDarkAqua, NSAutoresizingMaskOptions, NSColor, NSView,
        NSVisualEffectBlendingMode, NSVisualEffectMaterial, NSVisualEffectState,
        NSVisualEffectView, NSWindowOrderingMode,
    };

    let Some(mtm) = MainThreadMarker::new() else {
        return GlassOutcome::default();
    };
    let Ok(handle) = window.window_handle() else {
        return GlassOutcome::default();
    };
    let RawWindowHandle::AppKit(appkit) = handle.as_raw() else {
        return GlassOutcome::default();
    };

    // SAFETY: `ns_view` comes from winit's live AppKit window on the main thread.
    let content_view: &NSView = unsafe { &*appkit.ns_view.as_ptr().cast::<NSView>() };
    let Some(ns_window) = content_view.window() else {
        return GlassOutcome::default();
    };

    ns_window.setOpaque(false);
    ns_window.setBackgroundColor(Some(&NSColor::clearColor()));

    let appearance_name = unsafe {
        if dark {
            NSAppearanceNameDarkAqua
        } else {
            NSAppearanceNameAqua
        }
    };
    if let Some(appearance) = NSAppearance::appearanceNamed(appearance_name) {
        ns_window.setAppearance(Some(&appearance));
    }

    // Look for an already-installed `NSVisualEffectView` subview so repeated
    // theme or resize updates stay idempotent.
    let existing: Option<Retained<NSVisualEffectView>> = content_view
        .subviews()
        .iter()
        .find_map(|subview| subview.downcast::<NSVisualEffectView>().ok());

    if reduced {
        if let Some(effect) = existing {
            effect.removeFromSuperview();
        }
        return GlassOutcome::default();
    }

    let bounds = content_view.bounds();
    let effect = existing.unwrap_or_else(|| {
        let view = NSVisualEffectView::initWithFrame(NSVisualEffectView::alloc(mtm), bounds);
        view.setAutoresizingMask(
            NSAutoresizingMaskOptions::ViewWidthSizable
                | NSAutoresizingMaskOptions::ViewHeightSizable,
        );
        view.setBlendingMode(NSVisualEffectBlendingMode::BehindWindow);
        view.setMaterial(NSVisualEffectMaterial::HUDWindow);
        view.setState(NSVisualEffectState::Active);
        view.setWantsLayer(true);
        unsafe {
            content_view.addSubview_positioned_relativeTo(&view, NSWindowOrderingMode::Below, None);
        }
        view
    });

    effect.setFrame(bounds);
    effect.setState(NSVisualEffectState::Active);
    if let Some(layer) = effect.layer() {
        layer.setCornerRadius(f64::from(corner_radius.max(0.0)));
        layer.setMasksToBounds(true);
    }

    GlassOutcome {
        active: true,
        corner_radius_override: None,
    }
}

/// Whether the user turned animations off in the system's settings, for
/// `Theme.reduced-motion`. `false` where the system does not tell. On Linux it
/// asks the desktop portal, which may take half a second if that does not run
/// well, so call it once and not on every frame.
#[must_use]
pub fn prefers_reduced_motion() -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            SPI_GETCLIENTAREAANIMATION, SystemParametersInfoW,
        };

        let mut animates: windows_sys::core::BOOL = 1;
        // SAFETY: this action writes one `BOOL` to the pointer.
        let known = unsafe {
            SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut animates).cast(), 0)
        };
        known != 0 && animates == 0
    }
    #[cfg(target_os = "macos")]
    {
        objc2_app_kit::NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion()
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        portal::prefers_reduced_motion().unwrap_or(false)
    }
    #[cfg(not(any(windows, unix)))]
    {
        false
    }
}

/// The settings that the desktop portal hands out.
#[cfg(all(unix, not(target_os = "macos")))]
mod portal {
    use std::time::Duration;

    use zbus::{
        blocking::{Proxy, connection::Builder},
        zvariant::{OwnedValue, Value},
    };

    /// A namespace, a key, and whether its value means that animations are off.
    type Setting = (&'static str, &'static str, fn(&Value) -> bool);

    /// The common setting, then those of GNOME and KDE for portals that do not
    /// have it.
    const SETTINGS: [Setting; 3] = [
        ("org.freedesktop.appearance", "reduced-motion", |value| {
            matches!(value, Value::U32(1))
        }),
        (
            "org.gnome.desktop.interface",
            "enable-animations",
            |value| matches!(value, Value::Bool(false)),
        ),
        (
            "org.kde.kdeglobals.KDE",
            "AnimationDurationFactor",
            |value| match value {
                Value::Str(factor) => factor.parse() == Ok(0.0),
                Value::F64(factor) => *factor == 0.0,
                _ => false,
            },
        ),
    ];

    pub(super) fn prefers_reduced_motion() -> zbus::Result<bool> {
        let connection = Builder::session()?
            .method_timeout(Duration::from_millis(500))
            .build()?;
        let settings = Proxy::new(
            &connection,
            "org.freedesktop.portal.Desktop",
            "/org/freedesktop/portal/desktop",
            "org.freedesktop.portal.Settings",
        )?;
        for (namespace, key, is_reduced) in SETTINGS {
            match settings.call::<_, _, OwnedValue>("ReadOne", &(namespace, key)) {
                Ok(value) => {
                    if is_reduced(&value) {
                        return Ok(true);
                    }
                }
                // The portal answered that it has no such setting.
                Err(zbus::Error::MethodError(..)) => {}
                Err(error) => return Err(error),
            }
        }
        Ok(false)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn it_knows_each_desktops_way_to_say_it() {
            let reduced = [Value::U32(1), Value::Bool(false), Value::from("0")];
            let animated = [Value::U32(0), Value::Bool(true), Value::from("0.5")];
            for (index, (_, key, is_reduced)) in SETTINGS.into_iter().enumerate() {
                assert!(is_reduced(&reduced[index]), "{key}");
                assert!(!is_reduced(&animated[index]), "{key}");
            }
        }
    }
}

/// Gives `window` the keyboard focus, taking it from another application.
/// Windows only allows that to a process the foreground one named in
/// `AllowSetForegroundWindow`.
pub fn activate(window: &i_slint_backend_winit::winit::window::Window) {
    // winit's `focus_window` presses Alt to get past the foreground lock,
    // which would reach the application the user is in.
    #[cfg(windows)]
    if let Some(hwnd) = windows_handle(window) {
        // SAFETY: the handle belongs to `window`, which is alive.
        unsafe { windows_sys::Win32::UI::WindowsAndMessaging::SetForegroundWindow(hwnd) };
    }
    #[cfg(not(windows))]
    window.focus_window();
}

/// Keeps clicks on `window` from activating it. Only Windows needs this beyond
/// [`WindowRole::Notification`].
pub fn prevent_activation(window: &i_slint_backend_winit::winit::window::Window) {
    #[cfg(windows)]
    if let Some(hwnd) = windows_handle(window) {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GWL_EXSTYLE, GetWindowLongPtrW, SetWindowLongPtrW, WS_EX_NOACTIVATE,
        };
        // SAFETY: the handle belongs to `window`, which is alive, and only an
        // extended style bit changes.
        unsafe {
            let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style | WS_EX_NOACTIVATE as isize);
        }
    }
    #[cfg(not(windows))]
    let _ = window;
}

#[cfg(windows)]
fn windows_handle(
    window: &i_slint_backend_winit::winit::window::Window,
) -> Option<windows_sys::Win32::Foundation::HWND> {
    use i_slint_backend_winit::winit::raw_window_handle::{HasWindowHandle as _, RawWindowHandle};

    match window.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(handle) => Some(handle.hwnd.get() as _),
        _ => None,
    }
}

/// Whether `window` is a Wayland window, which can neither read nor choose its
/// position.
pub fn is_wayland(window: &i_slint_backend_winit::winit::window::Window) -> bool {
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        use i_slint_backend_winit::winit::raw_window_handle::{
            HasWindowHandle as _, RawWindowHandle,
        };
        window
            .window_handle()
            .is_ok_and(|handle| matches!(handle.as_raw(), RawWindowHandle::Wayland(_)))
    }
    #[cfg(not(all(unix, not(target_os = "macos"))))]
    {
        let _ = window;
        false
    }
}

/// The usable area and the scale factor of the monitor that shows `point`, or
/// of `window`'s own if none does. Only Windows leaves out the task bar: winit
/// reports whole monitors.
pub fn work_area_at(
    window: &i_slint_backend_winit::winit::window::Window,
    point: Point,
) -> Option<(Rect, f32)> {
    let area = |position: PhysicalPosition<i32>, width: u32, height: u32| Rect {
        x: position.x,
        y: position.y,
        width: i32::try_from(width).unwrap_or(i32::MAX),
        height: i32::try_from(height).unwrap_or(i32::MAX),
    };
    let bounds = |monitor: &i_slint_backend_winit::winit::monitor::MonitorHandle| {
        let size = monitor.size();
        area(monitor.position(), size.width, size.height)
    };
    let monitor = window
        .available_monitors()
        .find(|monitor| {
            let area = bounds(monitor);
            area.contains(point)
        })
        .or_else(|| window.current_monitor())?;
    let area = bounds(&monitor);
    #[cfg(windows)]
    let area = windows_work_area(&monitor).unwrap_or(area);
    Some((area, monitor.scale_factor() as f32))
}

#[cfg(windows)]
fn windows_work_area(
    monitor: &i_slint_backend_winit::winit::monitor::MonitorHandle,
) -> Option<Rect> {
    use i_slint_backend_winit::winit::platform::windows::MonitorHandleExtWindows as _;
    use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, HMONITOR, MONITORINFO};

    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: `info` is a valid MONITORINFO with its size set, and a monitor
    // that is gone makes the call fail instead of being accessed.
    let found = unsafe { GetMonitorInfoW(monitor.hmonitor() as HMONITOR, &mut info) };
    (found != 0).then(|| Rect {
        x: info.rcWork.left,
        y: info.rcWork.top,
        width: info.rcWork.right - info.rcWork.left,
        height: info.rcWork.bottom - info.rcWork.top,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renderer_classification_matches_names() {
        assert_eq!(classify_renderer("software"), ActiveRenderer::Software);
        assert_eq!(classify_renderer("sw"), ActiveRenderer::Software);
        assert_eq!(classify_renderer("femtovg-wgpu"), ActiveRenderer::Wgpu);
        assert_eq!(classify_renderer("femtovg"), ActiveRenderer::FemtoVgGl);
    }

    #[test]
    fn renderer_preference_resolves_explicit_choices() {
        if std::env::var_os("SLINT_BACKEND").is_some() {
            return;
        }
        assert_eq!(
            resolve_renderer_name(RendererPreference::Software),
            "software"
        );
        assert_eq!(
            resolve_renderer_name(RendererPreference::Auto),
            AUTO_RENDERER
        );
        let wgpu_name = resolve_renderer_name(RendererPreference::Wgpu);
        if cfg!(feature = "renderer-wgpu") {
            assert_eq!(wgpu_name, "femtovg-wgpu");
        } else {
            assert_eq!(wgpu_name, AUTO_RENDERER);
        }
    }
}
