use crate::types::{ConnectionMode, PollingRate, ProtocolKind};
use atk_hal::HidDeviceSummary;

pub const VID_ATK_NEARLINK: u16 = 0x373B;
pub const BITMOUSE_USAGE_PAGE: u16 = 0xFF05;
pub const BITMOUSE_USAGE: u16 = 0x0001;

#[derive(Debug, Clone)]
pub struct KnownDevice {
    pub name: &'static str,
    pub protocol: ProtocolKind,
    pub connection: ConnectionMode,
    pub default_max_rate: PollingRate,
}

/// Known BitMouse / NearLink VID+PID entries (dongles and wired receivers).
pub fn lookup_by_vid_pid(vid: u16, pid: u16) -> Option<KnownDevice> {
    if vid != VID_ATK_NEARLINK {
        return None;
    }
    match pid {
        // NearLink 2.4G nano / 8K dongles
        0x1216 | 0x1155 | 0x11DC | 0x124F => Some(KnownDevice {
            name: "ATK NearLink Mouse",
            protocol: ProtocolKind::BitMouseNearlink,
            connection: ConnectionMode::Wireless24G,
            default_max_rate: PollingRate::Hz1000,
        }),
        // Wired A9 Plus NK
        0x1224 => Some(KnownDevice {
            name: "ATK A9 Plus NK",
            protocol: ProtocolKind::BitMouseNearlink,
            connection: ConnectionMode::WiredUsb,
            default_max_rate: PollingRate::Hz1000,
        }),
        _ => None,
    }
}

/// Resolve exact product marketing name from BitMouse `(cid, mid)` handshake.
pub fn lookup_by_cid_mid(cid: u8, mid: u8) -> Option<&'static str> {
    match (cid, mid) {
        (2, 4) => Some("ATK A9 Plus NK"),
        (2, 5) => Some("ATK A9 Pro NK"),
        (2, 6) => Some("ATK A9 Ultra NK"),
        (1, 1) => Some("ATK X1 NK"),
        (1, 2) => Some("ATK F1 NK"),
        _ => None,
    }
}

/// Map `GetDeviceType` (cmd 26) byte to max supported polling rate & connection mode.
pub fn decode_device_type(code: u8) -> (ConnectionMode, PollingRate) {
    match code {
        0 => (ConnectionMode::Wireless24G, PollingRate::Hz1000),
        1 => (ConnectionMode::Wireless24G, PollingRate::Hz4000),
        2 => (ConnectionMode::WiredUsb, PollingRate::Hz1000),
        3 => (ConnectionMode::WiredUsb, PollingRate::Hz8000),
        4 => (ConnectionMode::Wireless24G, PollingRate::Hz2000),
        5 => (ConnectionMode::Wireless24G, PollingRate::Hz8000),
        6 => (ConnectionMode::WiredUsb, PollingRate::Hz2000),
        7 => (ConnectionMode::WiredUsb, PollingRate::Hz4000),
        _ => (ConnectionMode::Wireless24G, PollingRate::Hz1000),
    }
}

/// Pick the vendor-specific BitMouse/Nearlink HID interface (`UP=0xFF05, U=0x0001`).
pub fn find_bitmouse_interface(devices: &[HidDeviceSummary]) -> Option<&HidDeviceSummary> {
    devices.iter().find(|d| {
        d.vid == VID_ATK_NEARLINK
            && d.usage_page == BITMOUSE_USAGE_PAGE
            && d.usage == BITMOUSE_USAGE
            && d.caps.input_report_len >= 64
            && d.caps.output_report_len >= 64
    })
}
