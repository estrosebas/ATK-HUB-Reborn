use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct Win32MouseSettings {
    /// Windows pointer speed (1..=20, default 10).
    pub pointer_speed: u32,
    /// Lines scrolled per wheel notch (1..=100, default 3).
    pub wheel_scroll_lines: u32,
    /// True when Windows wheel scroll is set to "One screen at a time" (`0xFFFFFFFF`).
    pub wheel_scroll_page: bool,
    /// Windows "Enhance pointer precision" (mouse acceleration).
    pub enhance_pointer_precision: bool,
}

impl Default for Win32MouseSettings {
    fn default() -> Self {
        Self {
            pointer_speed: 10,
            wheel_scroll_lines: 3,
            wheel_scroll_page: false,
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

    let is_page = wheel == u32::MAX;
    Win32MouseSettings {
        pointer_speed: speed.clamp(1, 20),
        wheel_scroll_lines: if is_page { 3 } else { wheel.clamp(1, 100) },
        wheel_scroll_page: is_page,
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
    let val = if lines == u32::MAX {
        u32::MAX
    } else {
        lines.clamp(1, 100)
    };
    unsafe {
        SystemParametersInfoW(
            SPI_SETWHEELSCROLLLINES,
            val,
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

/// Lightweight native WinHTTP HTTPS GET helper (zero OpenSSL / reqwest bloat).
#[cfg(windows)]
pub fn http_get_bytes(host: &str, path: &str) -> Result<Vec<u8>, String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Networking::WinHttp::{
        WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, WINHTTP_FLAG_SECURE, WinHttpCloseHandle,
        WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryDataAvailable,
        WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
    };

    let to_wide = |s: &str| -> Vec<u16> {
        OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    };

    let ua = to_wide("ATK-HUB-Reborn/0.1");
    let host_w = to_wide(host);
    let path_w = to_wide(path);
    let method_w = to_wide("GET");

    unsafe {
        let session = WinHttpOpen(
            ua.as_ptr(),
            WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
            std::ptr::null(),
            std::ptr::null(),
            0,
        );
        if session.is_null() {
            return Err("WinHttpOpen failed".into());
        }

        let connect = WinHttpConnect(session, host_w.as_ptr(), 443, 0);
        if connect.is_null() {
            WinHttpCloseHandle(session);
            return Err("WinHttpConnect failed".into());
        }

        let request = WinHttpOpenRequest(
            connect,
            method_w.as_ptr(),
            path_w.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        );
        if request.is_null() {
            WinHttpCloseHandle(connect);
            WinHttpCloseHandle(session);
            return Err("WinHttpOpenRequest failed".into());
        }

        let ok = WinHttpSendRequest(request, std::ptr::null(), 0, std::ptr::null(), 0, 0, 0) != 0
            && WinHttpReceiveResponse(request, std::ptr::null_mut()) != 0;

        let mut out = Vec::new();
        if ok {
            loop {
                let mut avail: u32 = 0;
                if WinHttpQueryDataAvailable(request, &mut avail) == 0 || avail == 0 {
                    break;
                }
                let mut chunk = vec![0u8; avail as usize];
                let mut read: u32 = 0;
                if WinHttpReadData(
                    request,
                    chunk.as_mut_ptr() as *mut _,
                    avail,
                    &mut read,
                ) == 0
                    || read == 0
                {
                    break;
                }
                out.extend_from_slice(&chunk[..read as usize]);
                if out.len() > 8 * 1024 * 1024 {
                    break;
                }
            }
        }

        WinHttpCloseHandle(request);
        WinHttpCloseHandle(connect);
        WinHttpCloseHandle(session);

        if out.is_empty() {
            Err("empty HTTP response".into())
        } else {
            Ok(out)
        }
    }
}

#[cfg(not(windows))]
pub fn http_get_bytes(_host: &str, _path: &str) -> Result<Vec<u8>, String> {
    Err("WinHTTP only available on Windows".into())
}
