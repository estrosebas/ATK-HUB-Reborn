use crate::catalog::{decode_device_type, lookup_by_cid_mid, lookup_by_vid_pid};
use crate::types::{
    BatteryInfo, ConnectionMode, DeviceIdentity, DpiStage, LodLevel, MouseButtonType, MouseConfig,
    PollingRate, ProtocolError, ProtocolKind, SensorMode,
};
use atk_hal::{HidDeviceSummary, HidError, HidTransport};

const REPORT_ID: u8 = 0x08;
const CMD_CODE: u8 = 0x72;

// Exact BitMouse command IDs extracted from ATK HUB `filter-yfV4r1av.js`.
mod cmd {
    pub const SET_REPORT_RATE: u8 = 1;
    pub const SET_DPI: u8 = 2;
    pub const SET_SILENT_HEIGHT: u8 = 3;
    pub const GET_BATTERY_LEVEL: u8 = 7;
    pub const GET_CURRENT_MOUSE_CONFIG: u8 = 9;
    pub const SET_CURRENT_MOUSE_CONFIG: u8 = 10;
    pub const SET_LINEAR_CORRECTION: u8 = 11;
    pub const SET_RIPPLE_CONTROL: u8 = 12;
    pub const SET_MOTION_SYNC: u8 = 13;
    pub const GET_BATTERY_CHARGING_STATUS: u8 = 15;
    pub const SET_SENSOR_SLEEP_TIME: u8 = 21;
    pub const SET_STABILIZATION_TIME: u8 = 22;
    pub const GET_ADDRESS_DATA: u8 = 23;
    pub const GET_DEVICE_TYPE: u8 = 26;
    pub const GET_DEVICE_VERSION: u8 = 28;
    pub const SET_SENSOR_MODEL: u8 = 31;
    pub const GET_MOUSE_ONLINE_STATUS: u8 = 35;
    pub const MOUSE_CID_MID: u8 = 74;
    pub const GET_DONGLE_CONNECT_STATUS: u8 = 129;
    pub const GET_DONGLE_VERSION: u8 = 136;
    pub const GET_MOUSE_CID_MID_DONGLE: u8 = 137;
}

/// Target address inside BitMouse packet (`payload[4]`).
const TARGET_DONGLE_OR_WIRED: u8 = 0;
const TARGET_WIRELESS_MOUSE: u8 = 1;

/// Build a 64-byte BitMouse HID output report with exact checksum.
pub fn build_frame(
    target: u8,
    command_id: u8,
    param_len: u8,
    cmd_len: u8,
    params: &[u8],
) -> [u8; 64] {
    let mut tx = [0u8; 64];
    tx[0] = REPORT_ID;
    // payload lives at tx[1..64]
    tx[2] = CMD_CODE; // payload[1]
    tx[3] = param_len; // payload[2]
    tx[4] = 0x00; // payload[3] cmdSn
    tx[5] = target; // payload[4]
    tx[6] = command_id; // payload[5]
    tx[7] = cmd_len; // payload[6]

    let max_copy = params.len().min(64 - 8);
    tx[8..8 + max_copy].copy_from_slice(&params[..max_copy]);

    // payload[0] = sum(payload[1..63]) & 0xFF
    let sum: u32 = tx[2..64].iter().map(|&b| b as u32).sum();
    tx[1] = (sum & 0xFF) as u8;
    tx
}

pub struct BitMouseDriver<T: HidTransport> {
    transport: T,
    wired: bool,
}

impl<T: HidTransport> BitMouseDriver<T> {
    pub fn new(transport: T, wired: bool) -> Self {
        Self { transport, wired }
    }

    pub fn into_inner(self) -> T {
        self.transport
    }

    fn mouse_target(&self) -> u8 {
        if self.wired {
            TARGET_DONGLE_OR_WIRED
        } else {
            TARGET_WIRELESS_MOUSE
        }
    }

    fn exchange(
        &mut self,
        target: u8,
        command_id: u8,
        param_len: u8,
        cmd_len: u8,
        params: &[u8],
        timeout_ms: i32,
    ) -> Result<[u8; 64], ProtocolError> {
        let tx = build_frame(target, command_id, param_len, cmd_len, params);

        for _attempt in 0..3 {
            self.transport.flush_input();
            self.transport.write_report(&tx)?;

            let deadline = std::time::Instant::now()
                + std::time::Duration::from_millis(timeout_ms.max(80) as u64);

            while std::time::Instant::now() < deadline {
                let mut rx = [0u8; 64];
                let remaining = deadline
                    .saturating_duration_since(std::time::Instant::now())
                    .as_millis()
                    .clamp(10, 250) as i32;

                let n = self.transport.read_report(&mut rx, remaining)?;
                if n < 8 {
                    continue;
                }
                if rx[0] != REPORT_ID || rx[1] != CMD_CODE || rx[5] != command_id {
                    continue;
                }
                match rx[2] {
                    0x00 => return Ok(rx),
                    0x02 => {
                        // Device busy / intermediate ack; keep waiting briefly.
                        continue;
                    }
                    err => return Err(ProtocolError::DeviceError(err)),
                }
            }
        }
        Err(ProtocolError::Hid(HidError::Timeout))
    }

    pub fn get_dongle_connected(&mut self) -> Result<bool, ProtocolError> {
        if self.wired {
            return Ok(true);
        }
        let rx = self.exchange(TARGET_DONGLE_OR_WIRED, cmd::GET_DONGLE_CONNECT_STATUS, 3, 1, &[], 300)?;
        Ok(rx[7] != 0)
    }

    pub fn get_dongle_version(&mut self) -> Result<String, ProtocolError> {
        let rx = self.exchange(TARGET_DONGLE_OR_WIRED, cmd::GET_DONGLE_VERSION, 5, 3, &[], 300)?;
        Ok(format!("v{}.{}.{}", rx[7], rx[8], rx[9]))
    }

    pub fn get_device_type(&mut self) -> Result<(ConnectionMode, PollingRate), ProtocolError> {
        let rx = self.exchange(TARGET_DONGLE_OR_WIRED, cmd::GET_DEVICE_TYPE, 2, 1, &[], 300)?;
        Ok(decode_device_type(rx[7]))
    }

    pub fn is_mouse_online(&mut self) -> Result<bool, ProtocolError> {
        if self.wired {
            return Ok(true);
        }
        let rx = self.exchange(self.mouse_target(), cmd::GET_MOUSE_ONLINE_STATUS, 3, 1, &[], 300)?;
        // 0 = awake/online, non-zero = asleep
        Ok(rx[7] == 0)
    }

    pub fn get_cid_mid(&mut self) -> Result<(u8, u8), ProtocolError> {
        if let Ok(rx) = self.exchange(self.mouse_target(), cmd::MOUSE_CID_MID, 8, 6, &[], 350) {
            return Ok((rx[8], rx[9]));
        }
        // Fallback: ask the dongle directly (works even while the mouse is asleep!)
        let rx = self.exchange(
            TARGET_DONGLE_OR_WIRED,
            cmd::GET_MOUSE_CID_MID_DONGLE,
            8,
            6,
            &[],
            350,
        )?;
        Ok((rx[8], rx[9]))
    }

    pub fn get_mouse_version(&mut self) -> Result<String, ProtocolError> {
        let rx = self.exchange(self.mouse_target(), cmd::GET_DEVICE_VERSION, 5, 3, &[], 350)?;
        Ok(format!("v{}.{}.{}", rx[7], rx[8], rx[9]))
    }

    pub fn get_battery(&mut self) -> Result<BatteryInfo, ProtocolError> {
        let online = match self.is_mouse_online() {
            Ok(v) => v,
            Err(_) => false,
        };
        if !online {
            return Ok(BatteryInfo {
                percent: 0,
                charging: false,
                online: false,
            });
        }
        let lvl = self.exchange(self.mouse_target(), cmd::GET_BATTERY_LEVEL, 2, 1, &[], 350)?;
        let chg = self
            .exchange(
                self.mouse_target(),
                cmd::GET_BATTERY_CHARGING_STATUS,
                2,
                1,
                &[],
                300,
            )
            .map(|r| r[7] == 1)
            .unwrap_or(false);
        Ok(BatteryInfo {
            percent: lvl[7].min(100),
            charging: chg,
            online: true,
        })
    }

    /// Read the active mouse configuration packet (`GetCurrentMouseConfig = 9`).
    pub fn get_current_config(&mut self) -> Result<MouseConfig, ProtocolError> {
        let rx = self.exchange(
            self.mouse_target(),
            cmd::GET_CURRENT_MOUSE_CONFIG,
            20,
            18,
            &[],
            450,
        )?;
        Ok(parse_current_config(&rx))
    }

    /// Read the full DPI stage table from EEPROM via 7×10-byte `GetAddressData` reads.
    pub fn get_dpi_table(&mut self) -> Result<(u8, u8, Vec<DpiStage>), ProtocolError> {
        let mut raw = [0u8; 70];
        for chunk_idx in 0..7u16 {
            let addr = 10 * chunk_idx + 1;
            let params = [addr as u8, (addr >> 8) as u8, 10u8];
            let rx = self.exchange(
                self.mouse_target(),
                cmd::GET_ADDRESS_DATA,
                10,
                13,
                &params,
                400,
            )?;
            let dst_off = (chunk_idx * 10) as usize;
            raw[dst_off..dst_off + 10].copy_from_slice(&rx[10..20]);
        }
        Ok(parse_dpi_table(&raw))
    }

    /// Read a complete device snapshot (identity + battery + config + DPI table).
    pub fn read_full_snapshot(
        &mut self,
        summary: &HidDeviceSummary,
    ) -> Result<(DeviceIdentity, BatteryInfo, MouseConfig), ProtocolError> {
        let (conn_mode, max_rate) = self.get_device_type().unwrap_or_else(|_| {
            lookup_by_vid_pid(summary.vid, summary.pid)
                .map(|k| (k.connection, k.default_max_rate))
                .unwrap_or((ConnectionMode::Wireless24G, PollingRate::Hz1000))
        });

        let dongle_fw = if !self.wired {
            self.get_dongle_version().unwrap_or_else(|_| "—".to_string())
        } else {
            "—".to_string()
        };

        let battery = self.get_battery().unwrap_or_default();
        let (cid, mid) = self.get_cid_mid().unwrap_or((0, 0));
        let mouse_fw = if battery.online {
            self.get_mouse_version().unwrap_or_else(|_| "—".to_string())
        } else {
            "—".to_string()
        };

        let name = lookup_by_cid_mid(cid, mid)
            .or_else(|| lookup_by_vid_pid(summary.vid, summary.pid).map(|k| k.name))
            .unwrap_or("ATK NearLink Mouse")
            .to_string();

        let mut cfg = if battery.online {
            self.get_current_config().unwrap_or_default()
        } else {
            MouseConfig::default()
        };
        cfg.mouse_firmware = mouse_fw;
        cfg.dongle_firmware = dongle_fw;

        if battery.online {
            if let Ok((active_idx, stage_count, stages)) = self.get_dpi_table() {
                cfg.active_dpi_index = active_idx;
                cfg.dpi_stage_count = stage_count.clamp(1, 8);
                if !stages.is_empty() {
                    if cfg.current_dpi == 0 {
                        if let Some(st) = stages.get(active_idx as usize) {
                            cfg.current_dpi = st.x_dpi;
                        }
                    }
                    cfg.dpi_stages = stages;
                }
            }
        }

        let identity = DeviceIdentity {
            name,
            vid: summary.vid,
            pid: summary.pid,
            cid,
            mid,
            protocol: ProtocolKind::BitMouseNearlink,
            connection: conn_mode,
            hid_path: summary.path.clone(),
            max_polling_rate: max_rate,
        };

        Ok((identity, battery, cfg))
    }

    // ── Write commands ──────────────────────────────────────────────────────

    pub fn set_profile(&mut self, profile_index: u8) -> Result<(), ProtocolError> {
        let idx = profile_index.min(3);
        self.exchange(
            self.mouse_target(),
            cmd::SET_CURRENT_MOUSE_CONFIG,
            3,
            1,
            &[idx],
            400,
        )?;
        Ok(())
    }

    pub fn set_polling_rate(&mut self, rate: PollingRate) -> Result<(), ProtocolError> {
        self.exchange(
            self.mouse_target(),
            cmd::SET_REPORT_RATE,
            3,
            1,
            &[rate.to_bitmouse_code()],
            400,
        )?;
        Ok(())
    }

    pub fn set_dpi_stage(&mut self, stage: DpiStage) -> Result<(), ProtocolError> {
        let x = stage.x_dpi.clamp(50, 26000);
        let y = stage.y_dpi.clamp(50, 26000);
        // NOTE: BitMouse wire order for color is BGR (`b, g, r, 0`)!
        let params = [
            stage.index.min(7),
            (x & 0xFF) as u8,
            (x >> 8) as u8,
            (y & 0xFF) as u8,
            (y >> 8) as u8,
            stage.color_rgb[2], // B
            stage.color_rgb[1], // G
            stage.color_rgb[0], // R
            0x00,
            if stage.enabled { 1 } else { 0 },
        ];
        self.exchange(self.mouse_target(), cmd::SET_DPI, 12, 10, &params, 450)?;
        Ok(())
    }

    pub fn set_lod(&mut self, lod: LodLevel) -> Result<(), ProtocolError> {
        let params = [lod.silent_height(), lod.offset_calibration()];
        self.exchange(
            self.mouse_target(),
            cmd::SET_SILENT_HEIGHT,
            4,
            2,
            &params,
            400,
        )?;
        Ok(())
    }

    pub fn set_motion_sync(&mut self, enabled: bool) -> Result<(), ProtocolError> {
        self.exchange(
            self.mouse_target(),
            cmd::SET_MOTION_SYNC,
            3,
            1,
            &[u8::from(enabled)],
            400,
        )?;
        Ok(())
    }

    pub fn set_ripple_control(&mut self, enabled: bool) -> Result<(), ProtocolError> {
        self.exchange(
            self.mouse_target(),
            cmd::SET_RIPPLE_CONTROL,
            3,
            1,
            &[u8::from(enabled)],
            400,
        )?;
        Ok(())
    }

    pub fn set_linear_correction(&mut self, enabled: bool) -> Result<(), ProtocolError> {
        self.exchange(
            self.mouse_target(),
            cmd::SET_LINEAR_CORRECTION,
            3,
            1,
            &[u8::from(enabled)],
            400,
        )?;
        Ok(())
    }

    pub fn set_debounce_ms(&mut self, ms: u8) -> Result<(), ProtocolError> {
        let clamped = ms.min(30);
        self.exchange(
            self.mouse_target(),
            cmd::SET_STABILIZATION_TIME,
            3,
            1,
            &[clamped],
            400,
        )?;
        Ok(())
    }

    pub fn set_sleep_time_sec(&mut self, seconds: u16) -> Result<(), ProtocolError> {
        let clamped = seconds.clamp(10, 3600);
        let params = [(clamped & 0xFF) as u8, (clamped >> 8) as u8];
        self.exchange(
            self.mouse_target(),
            cmd::SET_SENSOR_SLEEP_TIME,
            5,
            2,
            &params,
            400,
        )?;
        Ok(())
    }

    pub fn set_sensor_mode(&mut self, mode: SensorMode) -> Result<(), ProtocolError> {
        self.exchange(
            self.mouse_target(),
            cmd::SET_SENSOR_MODEL,
            3,
            1,
            &[mode.to_wire()],
            400,
        )?;
        Ok(())
    }
}

/// Pure parser for `GetCurrentMouseConfig` (cmd 9) 64-byte response.
pub fn parse_current_config(rx: &[u8; 64]) -> MouseConfig {
    let mut cfg = MouseConfig::default();
    cfg.profile_index = rx[7].min(3);
    cfg.config_version = rx[8];
    cfg.polling_rate = PollingRate::from_bitmouse_code(rx[9]);
    cfg.current_dpi = u16::from_le_bytes([rx[10], rx[11]]);
    cfg.lod = LodLevel::from_offset_calibration(rx[12]);
    cfg.motion_sync = rx[13] != 0;
    cfg.linear_correction = rx[14] != 0;
    cfg.ripple_control = rx[15] != 0;
    cfg.sensor_sleep_sec = u16::from_le_bytes([rx[16], rx[17]]);
    cfg.debounce_ms = rx[18];
    cfg.buttons = [
        MouseButtonType::from_bitmouse_slot_byte(0, rx[19]),
        MouseButtonType::from_bitmouse_slot_byte(1, rx[20]),
        MouseButtonType::from_bitmouse_slot_byte(2, rx[21]),
        MouseButtonType::from_bitmouse_slot_byte(3, rx[22]),
        MouseButtonType::from_bitmouse_slot_byte(4, rx[23]),
    ];
    cfg.dpi_toggle_enabled = rx[24] != 0;
    cfg
}

/// Pure parser for the 70-byte EEPROM DPI table (`GetAddressData`).
pub fn parse_dpi_table(raw: &[u8; 70]) -> (u8, u8, Vec<DpiStage>) {
    let current_index = raw[0].min(7);
    let max_stages = raw[1].clamp(1, 8);
    let mut stages = Vec::with_capacity(8);
    for idx in 0..8u8 {
        let off = 2 + (idx as usize) * 8;
        if off + 8 > raw.len() {
            break;
        }
        let x_dpi = u16::from_le_bytes([raw[off], raw[off + 1]]);
        let y_dpi = u16::from_le_bytes([raw[off + 2], raw[off + 3]]);
        let b = raw[off + 4];
        let g = raw[off + 5];
        let r = raw[off + 6];
        stages.push(DpiStage {
            index: idx,
            x_dpi: if x_dpi == 0 { 800 } else { x_dpi },
            y_dpi: if y_dpi == 0 { 800 } else { y_dpi },
            color_rgb: [r, g, b],
            enabled: idx < max_stages,
        });
    }
    (current_index, max_stages, stages)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    struct MockTransport {
        sent: Vec<[u8; 64]>,
        replies: VecDeque<[u8; 64]>,
    }

    impl MockTransport {
        fn with_replies(replies: Vec<[u8; 64]>) -> Self {
            Self {
                sent: Vec::new(),
                replies: replies.into(),
            }
        }
    }

    impl HidTransport for MockTransport {
        fn write_report(&mut self, data: &[u8]) -> Result<usize, HidError> {
            let mut buf = [0u8; 64];
            let n = data.len().min(64);
            buf[..n].copy_from_slice(&data[..n]);
            self.sent.push(buf);
            Ok(n)
        }

        fn read_report(&mut self, buf: &mut [u8], timeout_ms: i32) -> Result<usize, HidError> {
            if timeout_ms == 0 {
                return Ok(0);
            }
            if let Some(pkt) = self.replies.pop_front() {
                let n = buf.len().min(64);
                buf[..n].copy_from_slice(&pkt[..n]);
                Ok(n)
            } else {
                Ok(0)
            }
        }
    }

    #[test]
    fn frame_checksum_and_layout_battery() {
        let tx = build_frame(TARGET_WIRELESS_MOUSE, cmd::GET_BATTERY_LEVEL, 2, 1, &[]);
        assert_eq!(tx[0], 0x08);
        assert_eq!(tx[2], 0x72);
        assert_eq!(tx[3], 2);
        assert_eq!(tx[4], 0);
        assert_eq!(tx[5], 1);
        assert_eq!(tx[6], 7);
        assert_eq!(tx[7], 1);
        let expected_sum = (0x72u32 + 2 + 0 + 1 + 7 + 1) as u8;
        assert_eq!(tx[1], expected_sum);
    }

    #[test]
    fn parse_real_battery_capture() {
        // Real hardware response captured from ATK A9 Plus NK: 0x54 = 84%
        let mut online_rx = [0u8; 64];
        online_rx[0] = 0x08;
        online_rx[1] = 0x72;
        online_rx[2] = 0x00;
        online_rx[5] = cmd::GET_MOUSE_ONLINE_STATUS;
        online_rx[7] = 0x00;

        let mut bat_rx = [0u8; 64];
        bat_rx[0..8].copy_from_slice(&[0x08, 0x72, 0x00, 0x05, 0x00, 0x07, 0x01, 0x54]);

        let mut chg_rx = [0u8; 64];
        chg_rx[0..8].copy_from_slice(&[0x08, 0x72, 0x00, 0x05, 0x00, 0x0F, 0x01, 0x00]);

        let mock = MockTransport::with_replies(vec![online_rx, bat_rx, chg_rx]);
        let mut drv = BitMouseDriver::new(mock, false);
        let info = drv.get_battery().expect("battery read");
        assert!(info.online);
        assert_eq!(info.percent, 84);
        assert!(!info.charging);
    }

    #[test]
    fn set_dpi_uses_bgr_wire_order() {
        let mut ok_rx = [0u8; 64];
        ok_rx[0] = 0x08;
        ok_rx[1] = 0x72;
        ok_rx[2] = 0x00;
        ok_rx[5] = cmd::SET_DPI;

        let mock = MockTransport::with_replies(vec![ok_rx]);
        let mut drv = BitMouseDriver::new(mock, false);
        drv.set_dpi_stage(DpiStage {
            index: 1,
            x_dpi: 1600,
            y_dpi: 1600,
            color_rgb: [0x11, 0x22, 0x33],
            enabled: true,
        })
        .expect("set dpi");

        let sent = drv.into_inner().sent[0];
        assert_eq!(sent[6], cmd::SET_DPI);
        assert_eq!(sent[8], 1); // index
        assert_eq!(u16::from_le_bytes([sent[9], sent[10]]), 1600);
        assert_eq!(u16::from_le_bytes([sent[11], sent[12]]), 1600);
        assert_eq!(sent[13], 0x33); // B
        assert_eq!(sent[14], 0x22); // G
        assert_eq!(sent[15], 0x11); // R
        assert_eq!(sent[17], 1); // enable
    }

    #[test]
    #[ignore = "Requires a real ATK NearLink mouse connected over USB/2.4G"]
    fn live_probe_connected_a9_plus_nk() {
        let devices = atk_hal::enumerate_atk_devices().expect("enumerate");
        for d in &devices {
            println!(
                "FOUND: {:04X}:{:04X} UP={:04X} U={:04X} caps=({},{},{}) prod={:?} path={}",
                d.vid,
                d.pid,
                d.usage_page,
                d.usage,
                d.caps.input_report_len,
                d.caps.output_report_len,
                d.caps.feature_report_len,
                d.product,
                d.path
            );
        }
        let iface = crate::catalog::find_bitmouse_interface(&devices)
            .expect("No BitMouse/NearLink HID interface found");
        let mut hid = atk_hal::DualHandleHid::open(&iface.path).expect("open HID");
        let tx = build_frame(TARGET_DONGLE_OR_WIRED, cmd::GET_DONGLE_VERSION, 5, 3, &[]);
        println!("TX dongle ver: {:02X?}", &tx[..12]);
        let wn = hid.write_report(&tx).expect("write");
        let mut rx = [0u8; 64];
        let rn = hid.read_report(&mut rx, 500).expect("read");
        println!("wrote={wn} read={rn} RX: {:02X?}", &rx[..16]);

        let mut drv = BitMouseDriver::new(hid, iface.pid == 0x1224);
        let (id, bat, cfg) = drv.read_full_snapshot(iface).expect("read snapshot");
        println!(
            "DETECTED: {} (VID={:04X} PID={:04X} CID={} MID={}) {:?} max={}",
            id.name,
            id.vid,
            id.pid,
            id.cid,
            id.mid,
            id.connection,
            id.max_polling_rate.short_label()
        );
        println!(
            "BATTERY: {}% (charging={}, online={})",
            bat.percent, bat.charging, bat.online
        );
        println!(
            "FW: mouse={} dongle={} | rate={} | DPI={} (idx {}/{}) | LOD={:?} | MS={} RC={} LC={} | debounce={}ms | sleep={}s",
            cfg.mouse_firmware,
            cfg.dongle_firmware,
            cfg.polling_rate.short_label(),
            cfg.current_dpi,
            cfg.active_dpi_index + 1,
            cfg.dpi_stage_count,
            cfg.lod,
            cfg.motion_sync,
            cfg.ripple_control,
            cfg.linear_correction,
            cfg.debounce_ms,
            cfg.sensor_sleep_sec
        );
        for st in cfg.dpi_stages.iter().take(cfg.dpi_stage_count as usize) {
            println!(
                "  DPI[{}]: {}x{} RGB({},{},{})",
                st.index + 1,
                st.x_dpi,
                st.y_dpi,
                st.color_rgb[0],
                st.color_rgb[1],
                st.color_rgb[2]
            );
        }

        // Round-trip test of SetLinearCorrection (toggle on -> read back -> restore original)
        let orig_lc = cfg.linear_correction;
        let test_val = !orig_lc;
        println!("Testing set_linear_correction({test_val})...");
        drv.set_linear_correction(test_val).expect("set_linear_correction");
        let after = drv.get_current_config().expect("get_current_config after");
        println!("After toggle: linear_correction={} (expected {test_val})", after.linear_correction);
        drv.set_linear_correction(orig_lc).expect("restore linear_correction");
        let restored = drv.get_current_config().expect("get_current_config restored");
        println!("Restored: linear_correction={} (expected {orig_lc})", restored.linear_correction);
        assert_eq!(after.linear_correction, test_val);
        assert_eq!(restored.linear_correction, orig_lc);
    }
}
