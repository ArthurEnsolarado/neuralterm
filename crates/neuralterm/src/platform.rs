//! The few things winit does not cover.

use winit::window::{Icon, Window, WindowAttributes};

/// Window look that depends on the system: rounded corners and a thin border.
pub fn decorate(attributes: WindowAttributes, border: u32) -> WindowAttributes {
    #[cfg(windows)]
    {
        use winit::platform::windows::{CornerPreference, WindowAttributesExtWindows};
        attributes
            .with_corner_preference(CornerPreference::Round)
            .with_border_color(Some(color(border)))
            .with_undecorated_shadow(true)
    }
    #[cfg(not(windows))]
    {
        let _ = border;
        attributes
    }
}

/// Whether the system draws the window border, so the terminal does not have to.
pub const SYSTEM_BORDER: bool = cfg!(windows);

pub fn set_border(window: &Window, border: u32) {
    #[cfg(windows)]
    {
        use winit::platform::windows::WindowExtWindows;
        window.set_border_color(Some(color(border)));
    }
    #[cfg(not(windows))]
    let _ = (window, border);
}

#[cfg(windows)]
fn color(rgb: u32) -> winit::platform::windows::Color {
    winit::platform::windows::Color::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

/// The app icon built into the executable, in the given size.
pub fn icon(size: u32) -> Option<Icon> {
    #[cfg(windows)]
    {
        use winit::dpi::PhysicalSize;
        use winit::platform::windows::IconExtWindows;
        Icon::from_resource(1, Some(PhysicalSize::new(size, size))).ok()
    }
    #[cfg(not(windows))]
    {
        let _ = size;
        None
    }
}

pub fn set_taskbar_icon(window: &Window, size: u32) {
    #[cfg(windows)]
    {
        use winit::platform::windows::WindowExtWindows;
        window.set_taskbar_icon(icon(size));
    }
    #[cfg(not(windows))]
    let _ = (window, size);
}

#[cfg(windows)]
fn hwnd(window: &Window) -> Option<windows_sys::Win32::Foundation::HWND> {
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};

    match window.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(handle) => Some(handle.hwnd.get() as _),
        _ => None,
    }
}

/// Whether Windows is waiting for part of the window to be painted again. Ask
/// before presenting: presenting marks the whole window as painted.
pub fn repaint_pending(window: &Window) -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Graphics::Gdi::GetUpdateRect;
        // SAFETY: the handle belongs to a live window of this process, and a null
        // rectangle only asks whether there is something to paint.
        hwnd(window)
            .is_some_and(|hwnd| unsafe { GetUpdateRect(hwnd, std::ptr::null_mut(), 0) != 0 })
    }
    #[cfg(not(windows))]
    {
        let _ = window;
        false
    }
}

/// Makes the whole window slightly see-through. Only Windows for now.
pub fn set_opacity(window: &Window, alpha: u8) {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GWL_EXSTYLE, GetWindowLongPtrW, LWA_ALPHA, SetLayeredWindowAttributes,
            SetWindowLongPtrW, WS_EX_LAYERED,
        };

        let Some(hwnd) = hwnd(window) else {
            return;
        };
        // SAFETY: the handle belongs to a live window of this process.
        unsafe {
            let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let layered = style | WS_EX_LAYERED as isize;
            if style != layered {
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, layered);
                SetLayeredWindowAttributes(hwnd, 0, alpha, LWA_ALPHA);
            }
        }
    }
    #[cfg(not(windows))]
    let _ = (window, alpha);
}

/// Programs print links; only ordinary web and mail ones are ever opened.
pub fn is_openable(uri: &str) -> bool {
    let lower = uri.to_ascii_lowercase();
    ["http://", "https://", "mailto:"]
        .iter()
        .any(|scheme| lower.starts_with(scheme))
        && !uri.chars().any(char::is_control)
}

pub fn open_link(uri: &str) {
    if !is_openable(uri) {
        return;
    }
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::Shell::ShellExecuteW;
        use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

        let wide = |text: &str| -> Vec<u16> { text.encode_utf16().chain([0]).collect() };
        let (verb, target) = (wide("open"), wide(uri));
        // SAFETY: both strings end in zero and outlive the call.
        unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                verb.as_ptr(),
                target.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            );
        }
    }
    #[cfg(not(windows))]
    {
        // Failing to open a link is not worth interrupting the terminal.
        let _ = std::process::Command::new("xdg-open").arg(uri).spawn();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_web_and_mail_links_open() {
        assert!(is_openable("https://example.com/a?b=1"));
        assert!(is_openable("MAILTO:someone@example.com"));
        assert!(!is_openable("file:///c:/windows/system32/calc.exe"));
        assert!(!is_openable("calc.exe"));
        assert!(!is_openable("https://a\u{0}b"));
    }
}
