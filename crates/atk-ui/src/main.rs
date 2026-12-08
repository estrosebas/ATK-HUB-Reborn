#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod mouse_art;
mod theme;
mod tray;
mod views;

use atk_core::{AppSettings, DeviceCommand, DeviceWorker, ToastKind};
use egui::{Color32, CornerRadius, RichText, Stroke, ViewportCommand, pos2, vec2};
use std::sync::Arc;
use std::time::Duration;
use theme::{
    ACCENT_ORANGE, BG_CANVAS, BG_ELEVATED, BG_SURFACE, BORDER_SUBTLE, STATUS_ERR, STATUS_OK,
    TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use tray::{SystemTray, TrayAction};
use views::mouse_config::ConfigViewState;
use views::{Screen, home, mouse_config};

const ICON_64_RGBA: &[u8] = include_bytes!("../assets/icon_64.rgba");

struct AtkHubRebornApp {
    worker: DeviceWorker,
    settings: AppSettings,
    screen: Screen,
    config_state: ConfigViewState,
    tray: Option<SystemTray>,
}

impl AtkHubRebornApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::install_theme(&cc.egui_ctx);
        let ctx_clone = cc.egui_ctx.clone();
        let repaint_cb = Arc::new(move || ctx_clone.request_repaint());
        let worker = DeviceWorker::spawn(repaint_cb);
        let settings = AppSettings::load();
        let tray = SystemTray::new();

        Self {
            worker,
            settings,
            screen: Screen::Home,
            config_state: ConfigViewState::default(),
            tray,
        }
    }
}

impl eframe::App for AtkHubRebornApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let snap = self.worker.snapshot();

        // Update system tray tooltip & poll tray menu actions
        if let Some(ref mut tray) = self.tray {
            let tooltip = if let Some(ref id) = snap.identity {
                if snap.battery.online {
                    format!("ATK HUB Reborn · {} ({}%)", id.name, snap.battery.percent)
                } else {
                    format!("ATK HUB Reborn · {} (Suspensión)", id.name)
                }
            } else {
                "ATK HUB Reborn · Sin dispositivo".to_string()
            };
            tray.update_tooltip(&tooltip);

            if let Some(action) = tray.poll_action() {
                match action {
                    TrayAction::Show => {
                        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                        ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                        ctx.send_viewport_cmd(ViewportCommand::Focus);
                    }
                    TrayAction::Quit => {
                        ctx.send_viewport_cmd(ViewportCommand::Close);
                    }
                }
            }
        }

        // If user disconnected while in MouseConfig, fall back to Home
        if snap.identity.is_none() && self.screen == Screen::MouseConfig {
            self.screen = Screen::Home;
            self.config_state.synced_from_hw = false;
        }

        // ── Top Bar ─────────────────────────────────────────────────────────
        egui::TopBottomPanel::top("atk_topbar")
            .exact_height(54.0)
            .frame(
                egui::Frame::new()
                    .fill(BG_SURFACE)
                    .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                    .inner_margin(egui::Margin::symmetric(18, 10)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    // Brand logo
                    let (logo_rect, _) = ui.allocate_exact_size(vec2(22.0, 22.0), egui::Sense::hover());
                    mouse_art::draw_atk_logo(ui.painter(), logo_rect.center(), 20.0, ACCENT_ORANGE);

                    ui.label(
                        RichText::new("ATK HUB")
                            .size(16.0)
                            .strong()
                            .color(TEXT_PRIMARY),
                    );
                    egui::Frame::new()
                        .fill(BG_ELEVATED)
                        .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(egui::Margin::symmetric(7, 2))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new("REBORN")
                                    .size(10.5)
                                    .strong()
                                    .color(ACCENT_ORANGE),
                            );
                        });

                    ui.add_space(18.0);

                    // Navigation pills
                    nav_pill(ui, "Inicio", self.screen == Screen::Home, || {
                        self.screen = Screen::Home;
                    });

                    if let Some(ref id) = snap.identity {
                        nav_pill(ui, &id.name, self.screen == Screen::MouseConfig, || {
                            self.screen = Screen::MouseConfig;
                        });
                    }

                    // Right controls
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let refresh_label = if snap.busy { "Sincronizando…" } else { "Actualizar" };
                        if ui
                            .add_enabled(
                                !snap.busy,
                                egui::Button::new(RichText::new(refresh_label).size(12.5))
                                    .fill(BG_ELEVATED)
                                    .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                                    .corner_radius(CornerRadius::same(7)),
                            )
                            .clicked()
                        {
                            self.worker.send(DeviceCommand::RefreshNow);
                            self.config_state.synced_from_hw = false;
                        }

                        if snap.identity.is_some() {
                            let bat_txt = if snap.battery.online {
                                format!("{}%", snap.battery.percent)
                            } else {
                                "Suspensión".to_string()
                            };
                            egui::Frame::new()
                                .fill(BG_ELEVATED)
                                .stroke(Stroke::new(1.0, BORDER_SUBTLE))
                                .corner_radius(CornerRadius::same(7))
                                .inner_margin(egui::Margin::symmetric(10, 4))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let (r, _) = ui.allocate_exact_size(vec2(26.0, 12.0), egui::Sense::hover());
                                        mouse_art::draw_battery_icon(
                                            ui.painter(),
                                            pos2(r.left(), r.top()),
                                            snap.battery.percent,
                                            snap.battery.charging,
                                            snap.battery.online,
                                        );
                                        ui.label(
                                            RichText::new(bat_txt)
                                                .size(12.5)
                                                .strong()
                                                .color(TEXT_PRIMARY),
                                        );
                                    });
                                });
                        }
                    });
                });
            });

        // ── Active Screen ───────────────────────────────────────────────────
        match self.screen {
            Screen::Home => {
                egui::CentralPanel::default()
                    .frame(egui::Frame::new().fill(BG_CANVAS))
                    .show(ctx, |ui| {
                        if home::show_home(ui, &snap, &mut self.settings, &self.worker) {
                            self.screen = Screen::MouseConfig;
                        }
                    });
            }
            Screen::MouseConfig => {
                mouse_config::show_mouse_config(
                    ctx,
                    &snap,
                    &mut self.settings,
                    &self.worker,
                    &mut self.config_state,
                );
            }
        }

        // ── Floating Toast Notification (auto-fades after 3.2s) ─────────────
        if let Some(ref toast) = snap.last_toast {
            if toast.created_at.elapsed() < Duration::from_millis(3200) {
                let accent = match toast.kind {
                    ToastKind::Success => STATUS_OK,
                    ToastKind::Error => STATUS_ERR,
                    ToastKind::Info => ACCENT_ORANGE,
                };
                egui::Area::new(egui::Id::new("atk_toast"))
                    .anchor(egui::Align2::RIGHT_BOTTOM, vec2(-18.0, -18.0))
                    .interactable(false)
                    .show(ctx, |ui| {
                        egui::Frame::new()
                            .fill(BG_SURFACE)
                            .stroke(Stroke::new(1.0, accent))
                            .corner_radius(CornerRadius::same(10))
                            .inner_margin(egui::Margin::symmetric(14, 9))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(&toast.message)
                                        .size(12.5)
                                        .strong()
                                        .color(TEXT_PRIMARY),
                                );
                            });
                    });
                ctx.request_repaint_after(Duration::from_millis(250));
            }
        }

        // Gentle tray/state tick every 500ms while idle (near-0% CPU)
        ctx.request_repaint_after(Duration::from_millis(500));
    }
}

fn nav_pill(ui: &mut egui::Ui, label: &str, active: bool, on_click: impl FnOnce()) {
    let btn = egui::Button::new(
        RichText::new(label)
            .size(13.0)
            .strong()
            .color(if active { Color32::WHITE } else { TEXT_SECONDARY }),
    )
    .fill(if active { BG_ELEVATED } else { Color32::TRANSPARENT })
    .stroke(if active {
        Stroke::new(1.0, ACCENT_ORANGE)
    } else {
        Stroke::NONE
    })
    .corner_radius(CornerRadius::same(8));

    if ui.add(btn).clicked() {
        on_click();
    }
}

fn main() -> eframe::Result<()> {
    let icon = egui::IconData {
        rgba: ICON_64_RGBA.to_vec(),
        width: 64,
        height: 64,
    };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("ATK HUB Reborn")
            .with_inner_size([1160.0, 740.0])
            .with_min_inner_size([960.0, 620.0])
            .with_icon(icon),
        ..Default::default()
    };

    eframe::run_native(
        "ATK HUB Reborn",
        options,
        Box::new(|cc| Ok(Box::new(AtkHubRebornApp::new(cc)))),
    )
}
