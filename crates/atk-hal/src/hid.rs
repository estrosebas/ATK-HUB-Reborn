use hidapi::{HidApi, HidDevice};
use serde::{Deserialize, Serialize};
use std::ffi::CString;
use std::fmt;

/// Known ATK / VXE / VGN vendor IDs.
pub const ATK_VENDOR_IDS: &[u16] = &[
    0x373B, // ATK / Nearlink / BitMouse
    0x3554, // CompX / VGN / VXE / ATK
    0x3710, // ATK
    0x3434, // Keychron/OEM
    0x25A7, // CompX alternate
    0x361D, // ATK alternate
];

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct HidCaps {
    pub input_report_len: u16,
    pub output_report_len: u16,
    pub feature_report_len: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HidDeviceSummary {
    pub path: String,
    pub vid: u16,
    pub pid: u16,
    pub usage_page: u16,
    pub usage: u16,
    pub interface_number: i32,
    pub product: String,
    pub manufacturer: String,
    pub serial: String,
    pub caps: HidCaps,
}

#[derive(Debug)]
pub enum HidError {
    Api(String),
    Open(String),
    Io(String),
    Timeout,
}

impl fmt::Display for HidError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Api(s) => write!(f, "HID API: {s}"),
            Self::Open(s) => write!(f, "HID open: {s}"),
            Self::Io(s) => write!(f, "HID I/O: {s}"),
            Self::Timeout => write!(f, "HID timeout"),
        }
    }
}

impl std::error::Error for HidError {}

/// Abstract byte-level HID transport so protocol drivers can be tested with mocks.
pub trait HidTransport: Send {
    fn write_report(&mut self, data: &[u8]) -> Result<usize, HidError>;
    fn read_report(&mut self, buf: &mut [u8], timeout_ms: i32) -> Result<usize, HidError>;
    fn flush_input(&mut self) {
        let mut scratch = [0u8; 64];
        while let Ok(n) = self.read_report(&mut scratch, 0) {
            if n == 0 {
                break;
            }
        }
    }
}

/// Dual-handle HID connection (separate write + read handles on Windows)
/// to avoid SRWLOCK contention between reads and writes.
pub struct DualHandleHid {
    write_dev: HidDevice,
    read_dev: HidDevice,
    pub caps: HidCaps,
    pub path: String,
}

impl DualHandleHid {
    pub fn open(path: &str) -> Result<Self, HidError> {
        let api = HidApi::new().map_err(|e| HidError::Api(e.to_string()))?;
        let cpath = CString::new(path).map_err(|e| HidError::Open(e.to_string()))?;
        let write_dev = api
            .open_path(&cpath)
            .map_err(|e| HidError::Open(format!("write handle: {e}")))?;
        let read_dev = api
            .open_path(&cpath)
            .map_err(|e| HidError::Open(format!("read handle: {e}")))?;
        let caps = query_hid_caps(path);
        Ok(Self {
            write_dev,
            read_dev,
            caps,
            path: path.to_string(),
        })
    }
}

impl HidTransport for DualHandleHid {
    fn write_report(&mut self, data: &[u8]) -> Result<usize, HidError> {
        let out_len = if self.caps.output_report_len > 0 {
            self.caps.output_report_len as usize
        } else {
            data.len()
        };
        if data.len() == out_len {
            self.write_dev
                .write(data)
                .map_err(|e| HidError::Io(e.to_string()))
        } else {
            let mut padded = vec![0u8; out_len];
            let copy_len = data.len().min(out_len);
            padded[..copy_len].copy_from_slice(&data[..copy_len]);
            self.write_dev
                .write(&padded)
                .map_err(|e| HidError::Io(e.to_string()))
        }
    }

    fn read_report(&mut self, buf: &mut [u8], timeout_ms: i32) -> Result<usize, HidError> {
        self.read_dev
            .read_timeout(buf, timeout_ms)
            .map_err(|e| HidError::Io(e.to_string()))
    }
}

/// Enumerate all connected HID interfaces belonging to ATK/VXE/VGN vendor IDs.
pub fn enumerate_atk_devices() -> Result<Vec<HidDeviceSummary>, HidError> {
    let api = HidApi::new().map_err(|e| HidError::Api(e.to_string()))?;
    let mut out = Vec::new();
    for info in api.device_list() {
        let vid = info.vendor_id();
        if !ATK_VENDOR_IDS.contains(&vid) {
            continue;
        }
        let path = info.path().to_string_lossy().into_owned();
        let caps = query_hid_caps(&path);
        out.push(HidDeviceSummary {
            path,
            vid,
            pid: info.product_id(),
            usage_page: info.usage_page(),
            usage: info.usage(),
            interface_number: info.interface_number(),
            product: info.product_string().unwrap_or("").to_string(),
            manufacturer: info.manufacturer_string().unwrap_or("").to_string(),
            serial: info.serial_number().unwrap_or("").to_string(),
            caps,
        });
    }
    Ok(out)
}

#[cfg(windows)]
pub fn query_hid_caps(path: &str) -> HidCaps {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Devices::HumanInterfaceDevice::{
        HIDP_CAPS, HidD_FreePreparsedData, HidD_GetPreparsedData, HidP_GetCaps,
    };
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };

    let wide: Vec<u16> = OsStr::new(path)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    unsafe {
        let handle = CreateFileW(
            wide.as_ptr(),
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            std::ptr::null(),
            OPEN_EXISTING,
            0,
            std::ptr::null_mut(),
        );
        if handle == INVALID_HANDLE_VALUE || handle.is_null() {
            return HidCaps::default();
        }
        let mut preparsed = 0isize;
        let mut result = HidCaps::default();
        if HidD_GetPreparsedData(handle, &mut preparsed) != 0 && preparsed != 0 {
            let mut caps: HIDP_CAPS = std::mem::zeroed();
            if HidP_GetCaps(preparsed, &mut caps) == 0x00110000 {
                result = HidCaps {
                    input_report_len: caps.InputReportByteLength,
                    output_report_len: caps.OutputReportByteLength,
                    feature_report_len: caps.FeatureReportByteLength,
                };
            }
            HidD_FreePreparsedData(preparsed);
        }
        CloseHandle(handle);
        result
    }
}

#[cfg(not(windows))]
pub fn query_hid_caps(_path: &str) -> HidCaps {
    HidCaps {
        input_report_len: 64,
        output_report_len: 64,
        feature_report_len: 0,
    }
}
