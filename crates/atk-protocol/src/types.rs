use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProtocolKind {
    BitMouseNearlink,
    CompX,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConnectionMode {
    Wireless24G,
    WiredUsb,
}

impl ConnectionMode {
    pub fn label_es(&self) -> &'static str {
        match self {
            Self::Wireless24G => "Receptor 2.4G NearLink",
            Self::WiredUsb => "Cable USB",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum PollingRate {
    Hz125,
    Hz250,
    Hz500,
    Hz1000,
    Hz2000,
    Hz4000,
    Hz8000,
}

impl PollingRate {
    pub const ALL: [Self; 7] = [
        Self::Hz125,
        Self::Hz250,
        Self::Hz500,
        Self::Hz1000,
        Self::Hz2000,
        Self::Hz4000,
        Self::Hz8000,
    ];

    pub fn hz(self) -> u16 {
        match self {
            Self::Hz125 => 125,
            Self::Hz250 => 250,
            Self::Hz500 => 500,
            Self::Hz1000 => 1000,
            Self::Hz2000 => 2000,
            Self::Hz4000 => 4000,
            Self::Hz8000 => 8000,
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::Hz125 => "125 Hz",
            Self::Hz250 => "250 Hz",
            Self::Hz500 => "500 Hz",
            Self::Hz1000 => "1000 Hz",
            Self::Hz2000 => "2000 Hz",
            Self::Hz4000 => "4000 Hz",
            Self::Hz8000 => "8000 Hz",
        }
    }

    /// Exact BitMouse wire code from `filter-yfV4r1av.js`.
    pub fn to_bitmouse_code(self) -> u8 {
        match self {
            Self::Hz1000 => 0,
            Self::Hz500 => 1,
            Self::Hz250 => 2,
            Self::Hz125 => 3,
            Self::Hz8000 => 4,
            Self::Hz4000 => 5,
            Self::Hz2000 => 6,
        }
    }

    pub fn from_bitmouse_code(code: u8) -> Self {
        match code {
            0 => Self::Hz1000,
            1 => Self::Hz500,
            2 => Self::Hz250,
            3 => Self::Hz125,
            4 => Self::Hz8000,
            5 => Self::Hz4000,
            6 => Self::Hz2000,
            _ => Self::Hz1000,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LodLevel {
    Low07mm,
    Med10mm,
    High20mm,
}

impl LodLevel {
    pub const ALL: [Self; 3] = [Self::Low07mm, Self::Med10mm, Self::High20mm];

    pub fn label_es(self) -> &'static str {
        match self {
            Self::Low07mm => "0.7 mm (Bajo)",
            Self::Med10mm => "1.0 mm (Medio)",
            Self::High20mm => "2.0 mm (Alto)",
        }
    }

    pub fn offset_calibration(self) -> u8 {
        match self {
            Self::Low07mm => 0,
            Self::Med10mm => 1,
            Self::High20mm => 2,
        }
    }

    pub fn silent_height(self) -> u8 {
        self.offset_calibration() + 1
    }

    pub fn from_offset_calibration(v: u8) -> Self {
        match v {
            0 => Self::Low07mm,
            1 => Self::Med10mm,
            _ => Self::High20mm,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SensorMode {
    Basic,
    Competitive,
    HighPerformance,
}

impl SensorMode {
    pub const ALL: [Self; 3] = [Self::Basic, Self::Competitive, Self::HighPerformance];

    pub fn label_es(self) -> &'static str {
        match self {
            Self::Basic => "Modo básico",
            Self::Competitive => "Firmware competitivo ATK",
            Self::HighPerformance => "Alto rendimiento",
        }
    }

    pub fn description_es(self) -> &'static str {
        match self {
            Self::Basic => "Menor consumo de batería para uso diario y oficina.",
            Self::Competitive => "Latencia optimizada y seguimiento constante para juegos competitivos.",
            Self::HighPerformance => "Máxima frecuencia de escaneo del sensor sin ahorro agresivo.",
        }
    }

    pub fn to_wire(self) -> u8 {
        match self {
            Self::Basic => 0,
            Self::Competitive => 1,
            Self::HighPerformance => 2,
        }
    }

    pub fn from_wire(v: u8) -> Self {
        match v {
            1 => Self::Competitive,
            2 => Self::HighPerformance,
            _ => Self::Basic,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MouseSkin {
    White,
    Black,
    RoseRed,
}

impl MouseSkin {
    pub const ALL: [Self; 3] = [Self::White, Self::Black, Self::RoseRed];

    pub fn label_es(self) -> &'static str {
        match self {
            Self::White => "Blanco",
            Self::Black => "Negro",
            Self::RoseRed => "Rojo rosa",
        }
    }

    pub fn swatch_rgb(self) -> [u8; 3] {
        match self {
            Self::White => [242, 244, 248],
            Self::Black => [34, 37, 44],
            Self::RoseRed => [231, 33, 71],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DpiStage {
    pub index: u8,
    pub x_dpi: u16,
    pub y_dpi: u16,
    pub color_rgb: [u8; 3],
    pub enabled: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatteryInfo {
    pub percent: u8,
    pub charging: bool,
    pub online: bool,
}

impl Default for BatteryInfo {
    fn default() -> Self {
        Self {
            percent: 0,
            charging: false,
            online: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MouseButtonType {
    LeftClick,
    RightClick,
    MiddleClick,
    Back,
    Forward,
    DpiCycle,
    Disabled,
    Custom(u8),
}

impl MouseButtonType {
    /// Decode BitMouse `button*Type` byte for a given physical slot (`0..5`).
    /// In BitMouse `GetCurrentMouseConfig`, `0` means the slot's default mouse function!
    pub fn from_bitmouse_slot_byte(slot: usize, b: u8) -> Self {
        let default_for_slot = match slot {
            0 => Self::LeftClick,
            1 => Self::RightClick,
            2 => Self::MiddleClick,
            3 => Self::Back,
            4 => Self::Forward,
            _ => Self::DpiCycle,
        };
        match b {
            0 => default_for_slot,
            1 => Self::LeftClick,
            2 => Self::RightClick,
            3 => Self::MiddleClick,
            4 => Self::Back,
            5 => Self::Forward,
            6 => Self::DpiCycle,
            0xFF => Self::Disabled,
            other => Self::Custom(other),
        }
    }

    pub fn label_es(self) -> &'static str {
        match self {
            Self::LeftClick => "Botón izquierdo",
            Self::RightClick => "Botón derecho",
            Self::MiddleClick => "Botón central",
            Self::Back => "Atrás",
            Self::Forward => "Avanzar",
            Self::DpiCycle => "Ciclo de DPI",
            Self::Disabled => "Desactivado",
            Self::Custom(_) => "Personalizado",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceIdentity {
    pub name: String,
    pub vid: u16,
    pub pid: u16,
    pub cid: u8,
    pub mid: u8,
    pub protocol: ProtocolKind,
    pub connection: ConnectionMode,
    pub hid_path: String,
    pub max_polling_rate: PollingRate,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MouseConfig {
    pub profile_index: u8,
    pub config_version: u8,
    pub mouse_firmware: String,
    pub dongle_firmware: String,
    pub polling_rate: PollingRate,
    pub current_dpi: u16,
    pub active_dpi_index: u8,
    pub dpi_stage_count: u8,
    pub dpi_stages: Vec<DpiStage>,
    pub lod: LodLevel,
    pub motion_sync: bool,
    pub linear_correction: bool,
    pub ripple_control: bool,
    pub sensor_sleep_sec: u16,
    pub debounce_ms: u8,
    pub sensor_mode: SensorMode,
    pub dpi_toggle_enabled: bool,
    pub buttons: [MouseButtonType; 5],
}

impl Default for MouseConfig {
    fn default() -> Self {
        Self {
            profile_index: 0,
            config_version: 0,
            mouse_firmware: "—".to_string(),
            dongle_firmware: "—".to_string(),
            polling_rate: PollingRate::Hz1000,
            current_dpi: 1600,
            active_dpi_index: 1,
            dpi_stage_count: 4,
            dpi_stages: vec![
                DpiStage {
                    index: 0,
                    x_dpi: 800,
                    y_dpi: 800,
                    color_rgb: [239, 68, 68],
                    enabled: true,
                },
                DpiStage {
                    index: 1,
                    x_dpi: 1600,
                    y_dpi: 1600,
                    color_rgb: [34, 197, 94],
                    enabled: true,
                },
                DpiStage {
                    index: 2,
                    x_dpi: 3200,
                    y_dpi: 3200,
                    color_rgb: [59, 130, 246],
                    enabled: true,
                },
                DpiStage {
                    index: 3,
                    x_dpi: 6400,
                    y_dpi: 6400,
                    color_rgb: [234, 179, 8],
                    enabled: true,
                },
            ],
            lod: LodLevel::Med10mm,
            motion_sync: false,
            linear_correction: false,
            ripple_control: false,
            sensor_sleep_sec: 120,
            debounce_ms: 4,
            sensor_mode: SensorMode::Competitive,
            dpi_toggle_enabled: true,
            buttons: [
                MouseButtonType::LeftClick,
                MouseButtonType::RightClick,
                MouseButtonType::MiddleClick,
                MouseButtonType::Back,
                MouseButtonType::Forward,
            ],
        }
    }
}

#[derive(Debug)]
pub enum ProtocolError {
    Hid(atk_hal::HidError),
    DeviceOffline,
    DeviceError(u8),
    InvalidResponse(&'static str),
}

impl fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Hid(e) => write!(f, "{e}"),
            Self::DeviceOffline => write!(f, "Ratón en suspensión o desconectado"),
            Self::DeviceError(code) => write!(f, "Error de protocolo del dispositivo (0x{code:02X})"),
            Self::InvalidResponse(msg) => write!(f, "Respuesta inválida: {msg}"),
        }
    }
}

impl std::error::Error for ProtocolError {}

impl From<atk_hal::HidError> for ProtocolError {
    fn from(value: atk_hal::HidError) -> Self {
        Self::Hid(value)
    }
}
