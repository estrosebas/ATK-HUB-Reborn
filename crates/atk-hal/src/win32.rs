use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct Win32MouseSettings {
    /// Windows pointer speed (1..=20, default 10).
    pub pointer_speed: u32,
    /// Lines scrolled per wheel notch (1..=100, default 3).
    pub wheel_scroll_lines: u32,
    /// Windows "Enhance pointer precision" (mouse acceleration).
    pub enhance_pointer_precision: bool,
}

impl Default for Win32MouseSettings {
    fn default() -> Self {
        Self {
            pointer_speed: 10,
            wheel_scroll_lines: 3,
            enhance_pointer_precision: false,
        }
    }
}

#[cfg(windows)]
pub fn get_win32_mouse_settings() -> Win32MouseSettings {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SPI_GETMOUSE, SPI_GETMOUSESPEED, SPI_GETWHEELSCROLLLINES, SystemParametersInfoW,
    };

    let mut speed: u32 = 10;
    let mut wheel: u32 = 3;
    let mut mouse_params: [i32; 3] = [0; 3];

    unsafe {
        SystemParametersInfoW(SPI_GETMOUSESPEED, 0, &mut speed as *mut _ as *mut _, 0);
        SystemParametersInfoW(
            SPI_GETWHEELSCROLLLINES,
            0,
            &mut wheel as *mut _ as *mut _,
            0,
        );
        SystemParametersInfoW(
            SPI_GETMOUSE,
            0,
            mouse_params.as_mut_ptr() as *mut _,
            0,
        );
    }

    Win32MouseSettings {
        pointer_speed: speed.clamp(1, 20),
        wheel_scroll_lines: wheel.clamp(1, 100),
        enhance_pointer_precision: mouse_params[2] != 0,
    }
}

#[cfg(not(windows))]
pub fn get_win32_mouse_settings() -> Win32MouseSettings {
    Win32MouseSettings::default()
}

#[cfg(windows)]
pub fn set_pointer_speed(speed: u32) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SPI_SETMOUSESPEED, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SystemParametersInfoW,
    };
    let clamped = speed.clamp(1, 20) as usize;
    unsafe {
        SystemParametersInfoW(
            SPI_SETMOUSESPEED,
            0,
            clamped as *mut _,
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        ) != 0
    }
}

#[cfg(not(windows))]
pub fn set_pointer_speed(_speed: u32) -> bool {
    false
}

#[cfg(windows)]
pub fn set_wheel_scroll_lines(lines: u32) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SPI_SETWHEELSCROLLLINES, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SystemParametersInfoW,
    };
    let clamped = lines.clamp(1, 100);
    unsafe {
        SystemParametersInfoW(
            SPI_SETWHEELSCROLLLINES,
            clamped,
            std::ptr::null_mut(),
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        ) != 0
    }
}

#[cfg(not(windows))]
pub fn set_wheel_scroll_lines(_lines: u32) -> bool {
    false
}

#[cfg(windows)]
pub fn set_enhance_pointer_precision(enabled: bool) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SPI_GETMOUSE, SPI_SETMOUSE, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE, SystemParametersInfoW,
    };
    let mut mouse_params: [i32; 3] = [6, 10, 0];
    unsafe {
        SystemParametersInfoW(SPI_GETMOUSE, 0, mouse_params.as_mut_ptr() as *mut _, 0);
        mouse_params[2] = if enabled { 1 } else { 0 };
        SystemParametersInfoW(
            SPI_SETMOUSE,
            0,
            mouse_params.as_mut_ptr() as *mut _,
            SPIF_UPDATEINIFILE | SPIF_SENDCHANGE,
        ) != 0
    }
}

#[cfg(not(windows))]
pub fn set_enhance_pointer_precision(_enabled: bool) -> bool {
    false
}

/// Locate the official ATK HUB `resources/main/app.asar` if installed on the system,
/// used optionally to load official mouse product photos without bundling them.
pub fn find_atk_main_asar() -> Option<PathBuf> {
    let candidates = [
        r"C:\Program Files\ATK HUB\resources\main\app.asar",
        r"C:\Program Files (x86)\ATK HUB\resources\main\app.asar",
    ];
    for c in candidates {
        let p = PathBuf::from(c);
        if p.is_file() {
            return Some(p);
        }
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let p = PathBuf::from(local)
            .join("Programs")
            .join("ATK HUB")
            .join("resources")
            .join("main")
            .join("app.asar");
        if p.is_file() {
            return Some(p);
        }
    }
    None
}
