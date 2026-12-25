//! System colour-scheme detection for the chrome.
//!
//! Slint 1.19 does not expose the platform theme, so Argentum asks the OS
//! directly. Switching themes while the browser is running (WM_SETTINGCHANGE)
//! is not handled yet — the value is read once at startup.

#[cfg(target_os = "windows")]
mod imp {
    use std::ffi::c_void;

    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};

    /// `HKCU\...\Themes\Personalize\AppsUseLightTheme` is `0` for the dark theme.
    /// The key is missing on old Windows builds; light is the safe default.
    pub fn is_dark() -> bool {
        let sub_key = to_wide("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");
        let value_name = to_wide("AppsUseLightTheme");
        let mut value: u32 = 1;
        let mut size = std::mem::size_of::<u32>() as u32;

        // SAFETY: both names are NUL-terminated UTF-16 buffers that outlive the
        // call, and `size`/`value` describe a single DWORD.
        let status = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                sub_key.as_ptr(),
                value_name.as_ptr(),
                RRF_RT_REG_DWORD,
                std::ptr::null_mut(),
                (&mut value as *mut u32).cast::<c_void>(),
                &mut size,
            )
        };
        status == 0 && value == 0
    }

    fn to_wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }
}

#[cfg(not(target_os = "windows"))]
mod imp {
    /// Linux/macOS theme detection lands with the Linux UI work (M1).
    pub fn is_dark() -> bool {
        false
    }
}

/// True when the operating system asks for a dark colour scheme.
pub fn is_dark() -> bool {
    imp::is_dark()
}
