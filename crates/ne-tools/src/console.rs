//! What has to be asked to each system in its own way.

use std::io::{self, Write};

pub fn print(text: &str) -> io::Result<()> {
    let mut out = io::stdout();
    out.write_all(text.as_bytes())?;
    out.flush()
}

#[cfg(windows)]
pub use self::windows::{KeyByKey, enable_colors, portuguese, size};

#[cfg(not(windows))]
pub use self::other::{KeyByKey, enable_colors, portuguese, size};

#[cfg(windows)]
mod windows {
    use std::mem::zeroed;

    use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;
    use windows_sys::Win32::System::Console::{
        CONSOLE_SCREEN_BUFFER_INFO, ENABLE_ECHO_INPUT, ENABLE_LINE_INPUT, ENABLE_PROCESSED_INPUT,
        ENABLE_VIRTUAL_TERMINAL_PROCESSING, GetConsoleMode, GetConsoleScreenBufferInfo,
        GetStdHandle, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, SetConsoleMode,
    };

    pub fn portuguese() -> bool {
        // SAFETY: no arguments. The low ten bits name the language; 0x16 is Portuguese.
        unsafe { GetUserDefaultUILanguage() & 0x3ff == 0x16 }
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

    /// Columns and rows of the window.
    pub fn size() -> Option<(usize, usize)> {
        // SAFETY: Windows fills in the struct.
        let info = unsafe {
            let mut info: CONSOLE_SCREEN_BUFFER_INFO = zeroed();
            let out = GetStdHandle(STD_OUTPUT_HANDLE);
            (GetConsoleScreenBufferInfo(out, &mut info) != 0).then_some(info)
        }?;
        let window = info.srWindow;
        let cols = usize::try_from(window.Right - window.Left + 1).ok()?;
        let rows = usize::try_from(window.Bottom - window.Top + 1).ok()?;
        Some((cols, rows))
    }

    /// While it exists, every key arrives at once, without being shown, and Ctrl+C is
    /// just another key.
    pub struct KeyByKey(Option<u32>);

    impl KeyByKey {
        pub fn new() -> Self {
            // SAFETY: as above.
            unsafe {
                let input = GetStdHandle(STD_INPUT_HANDLE);
                let mut mode = 0;
                if GetConsoleMode(input, &mut mode) == 0 {
                    return Self(None);
                }
                let off = ENABLE_ECHO_INPUT | ENABLE_LINE_INPUT | ENABLE_PROCESSED_INPUT;
                SetConsoleMode(input, mode & !off);
                Self(Some(mode))
            }
        }
    }

    impl Drop for KeyByKey {
        fn drop(&mut self) {
            if let Some(mode) = self.0 {
                // SAFETY: puts back the mode that was read from this same handle.
                unsafe {
                    SetConsoleMode(GetStdHandle(STD_INPUT_HANDLE), mode);
                }
            }
        }
    }
}

#[cfg(not(windows))]
mod other {
    pub fn portuguese() -> bool {
        std::env::var("LANG").is_ok_and(|lang| lang.starts_with("pt"))
    }

    pub fn enable_colors() {}

    pub fn size() -> Option<(usize, usize)> {
        let number = |name: &str| std::env::var(name).ok()?.parse().ok();
        Some((number("COLUMNS")?, number("LINES")?))
    }

    /// Here keys arrive a line at a time: Enter leaves.
    pub struct KeyByKey;

    impl KeyByKey {
        pub fn new() -> Self {
            Self
        }
    }
}
