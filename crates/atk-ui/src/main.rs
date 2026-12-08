#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod asset_cache;
mod mouse_art;
mod theme;
mod tray;
mod views;

use asset_cache::MouseTextureCache;
use atk_core::{AppSettings, DeviceCommand, DeviceWorker, ToastKind};
use egui::{Color32, CornerRadius, RichText, Stroke, ViewportCommand, pos2, vec2};
use std::sync::Arc;
use std::time::Duration;
use theme::{
    ATK_ORANGE, BG_CANVAS, BG_ELEVATED, BG_SIDEBAR, BG_SURFACE, BORDER_SUBTLE, STATUS_ERR,
    STATUS_OK, TEXT_PRIMARY, TEXT_SECONDARY,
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
    textures: MouseTextureCache,
}

impl AtkHubRebornApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::install_theme(&cc.egui_ctx);
        let ctx_clone = cc.egui_ctx.clone();
        let repaint_cb = Arc::new(move || ctx_clone.request_repaint());
        let worker = DeviceWorker::spawn(repaint_cb);
        let settings = AppSettings::load();
        let tray = SystemTray::new();
        let textures = MouseTextureCache::new();

        Self {
            worker,
            settings,
            screen: Screen::Home,
            config_state: ConfigViewState::default(),
            tray,
            textures,
        }
    }
}

impl eframe::App for AtkHubRebornApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.textures.poll_uploads(ctx);
        let snap = self.worker.snapshot();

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

        if snap.identity.is_none() && self.screen == Screen::MouseConfig {
            self.screen = Screen::Home;
            self.config_state.synced_from_hw = false;
        }

        // ── Minimal ATK HUB Top Bar ─────────────────────────────────────────
        egui::TopBottomPanel::top("atk_topbar")
            .exact_height(50.0_f32)
            .frame(
                egui::Frame::new()
                    .fill(BG_SIDEBAR)
                    .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                    .inner_margin(egui::Margin::symmetric(18, 8)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let (logo_rect, _) =
                        ui.allocate_exact_size(vec2(20.0_f32, 20.0_f32), egui::Sense::hover());
                    mouse_art::draw_atk_logo(
                        ui.painter(),
                        logo_rect.center(),
                        18.0_f32,
                        ATK_ORANGE,
                    );

                    ui.label(
                        RichText::new("ATK GEAR")
                            .size(13.5_f32)
                            .strong()
                            .color(TEXT_PRIMARY),
                    );

                    ui.add_space(20.0_f32);

                    nav_pill(ui, "Inicio", self.screen == Screen::Home, || {
                        self.screen = Screen::Home;
                    });

                    if let Some(ref id) = snap.identity {
                        nav_pill(ui, &id.name, self.screen == Screen::MouseConfig, || {
                            self.screen = Screen::MouseConfig;
                        });
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let refresh_label = if snap.busy { "Sincronizando…" } else { "Actualizar" };
                        if ui
                            .add_enabled(
                                !snap.busy,
                                egui::Button::new(
                                    RichText::new(refresh_label)
                                        .size(12.5_f32)
                                        .color(TEXT_SECONDARY),
                                )
                                .fill(BG_ELEVATED)
                                .stroke(Stroke::NONE)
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
                            ui.add_space(6.0_f32);
                            ui.label(
                                RichText::new(bat_txt)
                                    .size(12.5_f32)
                                    .color(TEXT_SECONDARY),
                            );
                            let (r, _) = ui
                                .allocate_exact_size(vec2(26.0_f32, 12.0_f32), egui::Sense::hover());
                            mouse_art::draw_battery_icon(
                                ui.painter(),
                                pos2(r.left(), r.top()),
                                snap.battery.percent,
                                snap.battery.charging,
                                snap.battery.online,
                            );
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
                        if home::show_home(
                            ui,
                            &snap,
                            &mut self.settings,
                            &self.worker,
                            &mut self.textures,
                        ) {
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
                    &mut self.textures,
                );
            }
        }

        // ── Subtle Toast Notification ───────────────────────────────────────
        if let Some(ref toast) = snap.last_toast {
            if toast.created_at.elapsed() < Duration::from_millis(2800) {
                let border = match toast.kind {
                    ToastKind::Success => STATUS_OK,
                    ToastKind::Error => STATUS_ERR,
                    ToastKind::Info => BORDER_SUBTLE,
                };
                egui::Area::new(egui::Id::new("atk_toast"))
                    .anchor(egui::Align2::RIGHT_BOTTOM, vec2(-18.0_f32, -18.0_f32))
                    .interactable(false)
                    .show(ctx, |ui| {
                        egui::Frame::new()
                            .fill(BG_SURFACE)
                            .stroke(Stroke::new(1.0_f32, border))
                            .corner_radius(CornerRadius::same(9))
                            .inner_margin(egui::Margin::symmetric(14, 9))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(&toast.message)
                                        .size(12.5_f32)
                                        .color(TEXT_PRIMARY),
                                );
                            });
                    });
                ctx.request_repaint_after(Duration::from_millis(250));
            }
        }

        ctx.request_repaint_after(Duration::from_millis(500));
    }
}

fn nav_pill(ui: &mut egui::Ui, label: &str, active: bool, on_click: impl FnOnce()) {
    let btn = egui::Button::new(
        RichText::new(label)
            .size(13.0_f32)
            .color(if active { Color32::WHITE } else { TEXT_SECONDARY }),
    )
    .fill(if active {
        BG_ELEVATED
    } else {
        Color32::TRANSPARENT
    })
    .stroke(Stroke::NONE)
    .corner_radius(CornerRadius::same(7));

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
            .with_inner_size([1160.0_f32, 740.0_f32])
            .with_min_inner_size([960.0_f32, 620.0_f32])
            .with_icon(icon),
        ..Default::default()
    };

    eframe::run_native(
        "ATK HUB Reborn",
        options,
        Box::new(|cc| Ok(Box::new(AtkHubRebornApp::new(cc)))),
    )
}
