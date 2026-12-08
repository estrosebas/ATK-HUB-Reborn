pub mod home;
pub mod mouse_config;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Home,
    MouseConfig,
}

/// Exact 8 sidebar entries from ATK HUB's `Configuración del ratón`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigTab {
    Buttons,
    Macros,
    Dpi,
    Performance,
    Parameters,
    Advanced,
    Profiles,
    Other,
}

impl ConfigTab {
    pub const ALL: [Self; 8] = [
        Self::Buttons,
        Self::Macros,
        Self::Dpi,
        Self::Performance,
        Self::Parameters,
        Self::Advanced,
        Self::Profiles,
        Self::Other,
    ];

    pub fn label_es(self) -> &'static str {
        match self {
            Self::Buttons => "Ajustes de reasignación",
            Self::Macros => "Ajustes de macros",
            Self::Dpi => "Ajustes de DPI",
            Self::Performance => "Ajustes de rendimiento",
            Self::Parameters => "Ajustes de parámetros",
            Self::Advanced => "Ajustes avanzados",
            Self::Profiles => "Gestión de perfiles",
            Self::Other => "Otros ajustes",
        }
    }
}
