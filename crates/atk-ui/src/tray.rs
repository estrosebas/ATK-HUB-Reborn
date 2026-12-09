use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

const ICON_64_RGBA: &[u8] = include_bytes!("../assets/icon_64.rgba");

pub struct SystemTray {
    tray: TrayIcon,
    show_id: tray_icon::menu::MenuId,
    quit_id: tray_icon::menu::MenuId,
    last_tooltip: String,
}

pub enum TrayAction {
    Show,
    Quit,
}

impl SystemTray {
    pub fn new() -> Option<Self> {
        let icon = Icon::from_rgba(ICON_64_RGBA.to_vec(), 64, 64).ok()?;
        let menu = Menu::new();
        let show_item = MenuItem::new("Abrir ATK HUB Reborn", true, None);
        let quit_item = MenuItem::new("Salir", true, None);
        let show_id = show_item.id().clone();
        let quit_id = quit_item.id().clone();
        let _ = menu.append(&show_item);
        let _ = menu.append(&quit_item);

        let initial_tooltip = "ATK HUB Reborn".to_string();
        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip(&initial_tooltip)
            .with_icon(icon)
            .build()
            .ok()?;

        Some(Self {
            tray,
            show_id,
            quit_id,
            last_tooltip: initial_tooltip,
        })
    }

    pub fn update_tooltip(&mut self, text: &str) {
        if self.last_tooltip != text {
            let _ = self.tray.set_tooltip(Some(text));
            self.last_tooltip = text.to_string();
        }
    }

    pub fn poll_action(&self) -> Option<TrayAction> {
        // 1. Context menu clicks (`Abrir ATK HUB Reborn` / `Salir`)
        if let Ok(ev) = MenuEvent::receiver().try_recv() {
            if ev.id == self.show_id {
                return Some(TrayAction::Show);
            }
            if ev.id == self.quit_id {
                return Some(TrayAction::Quit);
            }
        }
        // 2. Left click or double click on the tray icon restores the window immediately
        while let Ok(ev) = TrayIconEvent::receiver().try_recv() {
            match ev {
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
                | TrayIconEvent::DoubleClick {
                    button: MouseButton::Left,
                    ..
                } => return Some(TrayAction::Show),
                _ => {}
            }
        }
        None
    }
}
