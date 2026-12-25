//! The Slint platform of the small native windows, and what winit does not
//! offer them.

use std::cell::Cell;

use i_slint_backend_winit::{
    Backend,
    winit::{dpi::PhysicalPosition, window::WindowAttributes},
};
use slint::PlatformError;

use crate::placement::{Point, Rect};

/// The renderer unless `SLINT_BACKEND` names one. Windows and macOS render in
/// software: softbuffer keeps per-pixel alpha there (on macOS through the
/// workspace's softbuffer patch) and no GPU driver gets loaded. On Linux
/// softbuffer 0.4 has no alpha, so the windows render through OpenGL. Slint
/// only falls back to the software renderer when the GL one cannot be
/// constructed; without a usable driver, `SLINT_BACKEND=winit-software` forces
/// it.
const OVERLAY_RENDERER: &str = if cfg!(any(windows, target_os = "macos")) {
    "software"
} else {
    "femtovg"
};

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
    #[cfg(not(windows))]
    let _ = options;
    #[cfg(windows)]
    if !options.text_input {
        disable_ime();
    }

    let builder = Backend::builder()
        .with_renderer_name(renderer_name())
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
/// backend selector reads it, or [`OVERLAY_RENDERER`].
fn renderer_name() -> String {
    std::env::var("SLINT_BACKEND")
        .ok()
        .and_then(|backend| backend.strip_prefix("winit-").map(str::to_owned))
        .unwrap_or_else(|| OVERLAY_RENDERER.to_owned())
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
