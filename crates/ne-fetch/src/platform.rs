//! What has to be asked to each system in its own way.

use crate::info::Language;

#[cfg(windows)]
pub use self::windows::{battery, enable_colors, gpus, language, machine, screen, width};

#[cfg(not(windows))]
pub use self::other::{battery, enable_colors, gpus, language, machine, screen, width};

#[cfg(windows)]
mod windows {
    use std::ffi::c_void;
    use std::mem::zeroed;
    use std::ptr::{null, null_mut};

    use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;
    use windows_sys::Win32::Graphics::Gdi::{
        DEVMODEW, ENUM_CURRENT_SETTINGS, EnumDisplaySettingsW,
    };
    use windows_sys::Win32::System::Console::{
        CONSOLE_SCREEN_BUFFER_INFO, ENABLE_VIRTUAL_TERMINAL_PROCESSING, GetConsoleMode,
        GetConsoleScreenBufferInfo, GetStdHandle, STD_OUTPUT_HANDLE, SetConsoleMode,
    };
    use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};

    use super::Language;

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain([0]).collect()
    }

    /// A text value under `HKEY_LOCAL_MACHINE`.
    fn registry(key: &str, name: &str) -> Option<String> {
        let (key, name) = (wide(key), wide(name));
        let mut buffer = [0u16; 256];
        let mut bytes = size_of_val(&buffer) as u32;
        // SAFETY: the strings end in zero and `bytes` is the size of `buffer`.
        let status = unsafe {
            RegGetValueW(
                HKEY_LOCAL_MACHINE,
                key.as_ptr(),
                name.as_ptr(),
                RRF_RT_REG_SZ,
                null_mut(),
                buffer.as_mut_ptr().cast::<c_void>(),
                &mut bytes,
            )
        };
        if status != 0 {
            return None;
        }
        let end = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
        let text = String::from_utf16_lossy(&buffer[..end]).trim().to_owned();
        (!text.is_empty()).then_some(text)
    }

    pub fn machine() -> Option<String> {
        let key = r"HARDWARE\DESCRIPTION\System\BIOS";
        let product = registry(key, "SystemProductName")?;
        // Boards without a maker's name carry placeholders.
        if product.starts_with("To Be Filled") || product == "System Product Name" {
            return None;
        }
        Some(match registry(key, "SystemManufacturer") {
            Some(maker) if !product.starts_with(&maker) => format!("{maker} {product}"),
            _ => product,
        })
    }

    /// Every display adapter installed, including one that drives no screen.
    pub fn gpus() -> Vec<String> {
        let class =
            r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}";
        let mut names: Vec<String> = Vec::new();
        for index in 0..16 {
            let Some(name) = registry(&format!(r"{class}\{index:04}"), "DriverDesc") else {
                continue;
            };
            let virtual_adapter = name.contains("Basic Display") || name.contains("Remote");
            if !virtual_adapter && !names.contains(&name) {
                names.push(name);
            }
        }
        names
    }

    pub fn screen() -> Option<String> {
        // SAFETY: `mode` is a plain struct that Windows fills in, with its size declared.
        let mode = unsafe {
            let mut mode: DEVMODEW = zeroed();
            mode.dmSize = size_of::<DEVMODEW>() as u16;
            (EnumDisplaySettingsW(null(), ENUM_CURRENT_SETTINGS, &mut mode) != 0).then_some(mode)
        }?;
        Some(format!(
            "{} x {} @ {} Hz",
            mode.dmPelsWidth, mode.dmPelsHeight, mode.dmDisplayFrequency
        ))
    }

    /// Charge in percent and whether the charger is connected.
    pub fn battery() -> Option<(u8, bool)> {
        // SAFETY: Windows fills in the struct.
        let status = unsafe {
            let mut status: SYSTEM_POWER_STATUS = zeroed();
            (GetSystemPowerStatus(&mut status) != 0).then_some(status)
        }?;
        // 128 means there is no battery, 255 that the charge is unknown.
        (status.BatteryFlag & 128 == 0 && status.BatteryLifePercent <= 100)
            .then_some((status.BatteryLifePercent, status.ACLineStatus == 1))
    }

    pub fn language() -> Language {
        // SAFETY: no arguments.
        let id = unsafe { GetUserDefaultUILanguage() };
        // The low ten bits name the language; 0x16 is Portuguese.
        if id & 0x3ff == 0x16 {
            Language::Portuguese
        } else {
            Language::English
        }
    }

    pub fn enable_colors() {
        // SAFETY: the handle comes from Windows and the calls only read and write its mode.
        unsafe {
            let out = GetStdHandle(STD_OUTPUT_HANDLE);
            let mut mode = 0;
            if GetConsoleMode(out, &mut mode) != 0 {
                SetConsoleMode(out, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING);
            }
        }
    }

    pub fn width() -> Option<usize> {
        // SAFETY: Windows fills in the struct.
        let info = unsafe {
            let mut info: CONSOLE_SCREEN_BUFFER_INFO = zeroed();
            let out = GetStdHandle(STD_OUTPUT_HANDLE);
            (GetConsoleScreenBufferInfo(out, &mut info) != 0).then_some(info)
        }?;
        usize::try_from(info.srWindow.Right - info.srWindow.Left + 1).ok()
    }
}

#[cfg(not(windows))]
mod other {
    use super::Language;

    pub fn machine() -> Option<String> {
        std::fs::read_to_string("/sys/devices/virtual/dmi/id/product_name")
            .ok()
            .map(|name| name.trim().to_owned())
    }

    pub fn gpus() -> Vec<String> {
        Vec::new()
    }

    pub fn screen() -> Option<String> {
        None
    }

    pub fn battery() -> Option<(u8, bool)> {
        None
    }

    pub fn language() -> Language {
        Language::from_code(&std::env::var("LANG").unwrap_or_default())
    }

    pub fn enable_colors() {}

    pub fn width() -> Option<usize> {
        std::env::var("COLUMNS").ok()?.parse().ok()
    }
}
