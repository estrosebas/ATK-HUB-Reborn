pub mod home;
pub mod mouse_config;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Home,
    MouseConfig,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigTab {
    Buttons,
    Dpi,
    Performance,
    Parameters,
    Other,
}

impl ConfigTab {
    pub const ALL: [Self; 5] = [
        Self::Buttons,
        Self::Dpi,
        Self::Performance,
        Self::Parameters,
        Self::Other,
    ];

    pub fn label_es(self) -> &'static str {
        match self {
            Self::Buttons => "Ajustes de reasignación",
            Self::Dpi => "Ajustes de DPI",
            Self::Performance => "Ajustes de rendimiento",
            Self::Parameters => "Ajustes de parámetros",
            Self::Other => "Otros ajustes",
        }
    }
}
