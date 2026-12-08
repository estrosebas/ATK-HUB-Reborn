#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod asset_cache;
mod mouse_art;
mod theme;
mod tray;
mod views;

use asset_cache::{AssetCache, WALLPAPER_PRESETS, draw_cover_wallpaper};
use atk_core::{AppSettings, DeviceCommand, DeviceWorker, ToastKind};
use egui::{Align2, Color32, CornerRadius, FontId, RichText, Sense, Stroke, ViewportCommand, pos2, vec2};
use std::sync::Arc;
use std::time::Duration;
use theme::{
    ACTIVE_BG, ACTIVE_FG, ATK_ORANGE, BG_CANVAS, GLASS_ELEVATED, GLASS_NAV, GLASS_PILL,
    GLASS_PILL_ACTIVE, HAIRLINE, STATUS_ERR, STATUS_OK, TEXT_PRIMARY, TEXT_SECONDARY,
};
use tray::{SystemTray, TrayAction};
use views::mouse_config::ConfigViewState;
use views::{ConfigTab, Screen, home, mouse_config};

const ICON_64_RGBA: &[u8] = include_bytes!("../assets/icon_64.rgba");

struct AtkHubRebornApp {
    worker: DeviceWorker,
    settings: AppSettings,
    screen: Screen,
    config_state: ConfigViewState,
    tray: Option<SystemTray>,
    assets: AssetCache,
    wallpaper_picker_open: bool,
}

impl AtkHubRebornApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::install_theme(&cc.egui_ctx);
        let ctx_clone = cc.egui_ctx.clone();
        let repaint_cb = Arc::new(move || ctx_clone.request_repaint());
        let worker = DeviceWorker::spawn(repaint_cb);
        let settings = AppSettings::load();
        let tray = SystemTray::new();
        let assets = AssetCache::new();

        Self {
            worker,
            settings,
            screen: Screen::Home,
            config_state: ConfigViewState::default(),
            tray,
            assets,
            wallpaper_picker_open: false,
        }
    }
}

impl eframe::App for AtkHubRebornApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.assets.poll_uploads(ctx);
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

        // ── Full-bleed Wallpaper Layer behind entire app ────────────────────
        let screen_rect = ctx.screen_rect();
        let wall_tex = self
            .assets
            .get_or_load_wallpaper(
                ctx,
                &self.settings.wallpaper_id,
                self.settings.custom_wallpaper_path.as_deref(),
            )
            .cloned();

        // `LayerId::background()` is guaranteed by egui to render behind all panels/windows
        let bg_painter = ctx.layer_painter(egui::LayerId::background());
        bg_painter.rect_filled(screen_rect, CornerRadius::ZERO, BG_CANVAS);
        if let Some(ref tex) = wall_tex {
            draw_cover_wallpaper(&bg_painter, screen_rect, tex);
            // Darken bright wallpapers slightly so white UI stays legible
            let scrim_alpha = if matches!(self.settings.wallpaper_id.as_str(), "liweitan" | "metal") {
                135
            } else {
                48
            };
            bg_painter.rect_filled(
                screen_rect,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(6, 10, 20, scrim_alpha),
            );
        }

        // ── Exact ATK HUB Translucent Top Navbar (48px) ─────────────────────
        egui::TopBottomPanel::top("atk_topbar")
            .exact_height(48.0_f32)
            .frame(
                egui::Frame::new()
                    .fill(GLASS_NAV)
                    .stroke(Stroke::new(1.0_f32, HAIRLINE))
                    .inner_margin(egui::Margin::symmetric(14, 8)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    // Combined `[ATK bolt] ATK GEAR | [↩] Inicio` rounded pill (exact ATK HUB!)
                    let (brand_rect, brand_resp) =
                        ui.allocate_exact_size(vec2(174.0_f32, 30.0_f32), Sense::click());
                    let p = ui.painter();
                    let pill_fill = if self.screen == Screen::Home || brand_resp.hovered() {
                        GLASS_PILL_ACTIVE
                    } else {
                        GLASS_PILL
                    };
                    p.rect_filled(brand_rect, CornerRadius::same(15), pill_fill);
                    mouse_art::draw_atk_logo(
                        p,
                        pos2(brand_rect.left() + 17.0_f32, brand_rect.center().y),
                        16.0_f32,
                        ATK_ORANGE,
                    );
                    p.text(
                        pos2(brand_rect.left() + 31.0_f32, brand_rect.center().y),
                        Align2::LEFT_CENTER,
                        "ATK GEAR",
                        FontId::proportional(11.5_f32),
                        TEXT_PRIMARY,
                    );
                    // Vertical separator
                    let sep_x = brand_rect.left() + 100.0_f32;
                    p.line_segment(
                        [
                            pos2(sep_x, brand_rect.top() + 7.0_f32),
                            pos2(sep_x, brand_rect.bottom() - 7.0_f32),
                        ],
                        Stroke::new(1.0_f32, HAIRLINE),
                    );
                    mouse_art::draw_navbar_icon(
                        p,
                        pos2(sep_x + 15.0_f32, brand_rect.center().y),
                        "home_back",
                        TEXT_PRIMARY,
                    );
                    p.text(
                        pos2(sep_x + 28.0_f32, brand_rect.center().y),
                        Align2::LEFT_CENTER,
                        "Inicio",
                        FontId::proportional(12.5_f32),
                        TEXT_PRIMARY,
                    );
                    if brand_resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if brand_resp.clicked() {
                        self.screen = Screen::Home;
                    }

                    // Active device tab pill (`ATK A9 Plus ...   ×`)
                    if let Some(ref id) = snap.identity {
                        if self.screen == Screen::MouseConfig {
                            ui.add_space(6.0_f32);
                            let (tab_rect, tab_resp) =
                                ui.allocate_exact_size(vec2(146.0_f32, 30.0_f32), Sense::click());
                            let p = ui.painter();
                            p.rect_filled(tab_rect, CornerRadius::same(15), GLASS_PILL_ACTIVE);
                            let short_name = if id.name.len() > 13 {
                                format!("{}…", &id.name[..12])
                            } else {
                                id.name.clone()
                            };
                            p.text(
                                pos2(tab_rect.left() + 14.0_f32, tab_rect.center().y),
                                Align2::LEFT_CENTER,
                                short_name,
                                FontId::proportional(12.5_f32),
                                TEXT_PRIMARY,
                            );

                            let close_rect = egui::Rect::from_center_size(
                                pos2(tab_rect.right() - 16.0_f32, tab_rect.center().y),
                                vec2(20.0_f32, 20.0_f32),
                            );
                            let close_resp = ui.interact(
                                close_rect,
                                ui.id().with("close_dev_tab"),
                                Sense::click(),
                            );
                            p.text(
                                close_rect.center(),
                                Align2::CENTER_CENTER,
                                "×",
                                FontId::proportional(14.5_f32),
                                if close_resp.hovered() {
                                    Color32::WHITE
                                } else {
                                    TEXT_SECONDARY
                                },
                            );
                            if close_resp.clicked() {
                                self.screen = Screen::Home;
                            } else if tab_resp.clicked() {
                                self.screen = Screen::MouseConfig;
                            }
                        }
                    }

                    // Right monochrome icon toolbar (exact ATK HUB icon rhythm)
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 6.0_f32;

                        if navbar_icon_button(ui, "settings", "Otros ajustes") {
                            if snap.identity.is_some() {
                                self.screen = Screen::MouseConfig;
                                self.config_state.active_tab = ConfigTab::Other;
                            }
                        }

                        if navbar_icon_button(ui, "refresh", "Actualizar estado del ratón") {
                            self.worker.send(DeviceCommand::RefreshNow);
                            self.config_state.synced_from_hw = false;
                        }

                        if navbar_icon_button(ui, "wallpaper", "Fondos de pantalla y tema") {
                            self.wallpaper_picker_open = !self.wallpaper_picker_open;
                        }
                    });
                });
            });

        // ── Active Screen ───────────────────────────────────────────────────
        match self.screen {
            Screen::Home => {
                egui::CentralPanel::default()
                    .frame(egui::Frame::new().fill(Color32::TRANSPARENT))
                    .show(ctx, |ui| {
                        if home::show_home(
                            ui,
                            &snap,
                            &mut self.settings,
                            &self.worker,
                            &mut self.assets,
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
                    &mut self.assets,
                );
            }
        }

        // ── Floating Wallpaper Picker Popover ───────────────────────────────
        if self.wallpaper_picker_open {
            egui::Window::new("Fondos de pantalla")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::RIGHT_TOP, vec2(-16.0_f32, 56.0_f32))
                .default_width(290.0_f32)
                .show(ctx, |ui| {
                    ui.label(
                        RichText::new("Fondos oficiales de ATK HUB")
                            .size(12.0_f32)
                            .color(TEXT_SECONDARY),
                    );
                    ui.add_space(6.0_f32);

                    for wp in WALLPAPER_PRESETS {
                        let active = self.settings.wallpaper_id == wp.id;
                        if ui
                            .add_sized(
                                vec2(ui.available_width(), 30.0_f32),
                                egui::Button::new(
                                    RichText::new(wp.label_es)
                                        .size(12.5_f32)
                                        .color(if active { ACTIVE_FG } else { TEXT_PRIMARY }),
                                )
                                .fill(if active { ACTIVE_BG } else { GLASS_PILL })
                                .stroke(Stroke::NONE)
                                .corner_radius(CornerRadius::same(7)),
                            )
                            .clicked()
                        {
                            self.settings.wallpaper_id = wp.id.to_string();
                            self.settings.save();
                        }
                    }

                    ui.add_space(8.0_f32);
                    if ui
                        .add_sized(
                            vec2(ui.available_width(), 32.0_f32),
                            egui::Button::new(
                                RichText::new("Elegir imagen local…")
                                    .size(12.5_f32)
                                    .color(TEXT_PRIMARY),
                            )
                            .fill(GLASS_PILL_ACTIVE)
                            .stroke(Stroke::new(1.0_f32, HAIRLINE))
                            .corner_radius(CornerRadius::same(7)),
                        )
                        .clicked()
                    {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Imágenes", &["png", "jpg", "jpeg", "webp"])
                            .pick_file()
                        {
                            self.settings.wallpaper_id = "custom".to_string();
                            self.settings.custom_wallpaper_path =
                                Some(path.to_string_lossy().into_owned());
                            self.settings.save();
                        }
                    }

                    ui.add_space(6.0_f32);
                    if ui
                        .add_sized(
                            vec2(ui.available_width(), 28.0_f32),
                            egui::Button::new(
                                RichText::new("Cerrar")
                                    .size(12.0_f32)
                                    .color(TEXT_SECONDARY),
                            )
                            .fill(Color32::TRANSPARENT)
                            .stroke(Stroke::NONE),
                        )
                        .clicked()
                    {
                        self.wallpaper_picker_open = false;
                    }
                });
        }

        // ── Subtle Toast Notification ───────────────────────────────────────
        if let Some(ref toast) = snap.last_toast {
            if toast.created_at.elapsed() < Duration::from_millis(2800) {
                let border = match toast.kind {
                    ToastKind::Success => STATUS_OK,
                    ToastKind::Error => STATUS_ERR,
                    ToastKind::Info => HAIRLINE,
                };
                egui::Area::new(egui::Id::new("atk_toast"))
                    .anchor(Align2::RIGHT_BOTTOM, vec2(-18.0_f32, -18.0_f32))
                    .interactable(false)
                    .show(ctx, |ui| {
                        egui::Frame::new()
                            .fill(GLASS_ELEVATED)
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

fn navbar_icon_button(ui: &mut egui::Ui, icon_kind: &str, tooltip: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(30.0_f32, 30.0_f32), Sense::click());
    let p = ui.painter();
    if resp.hovered() {
        p.rect_filled(rect, CornerRadius::same(7), GLASS_PILL_ACTIVE);
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    mouse_art::draw_navbar_icon(
        p,
        rect.center(),
        icon_kind,
        if resp.hovered() {
            Color32::WHITE
        } else {
            TEXT_SECONDARY
        },
    );
    let clicked = resp.clicked();
    resp.on_hover_text(tooltip);
    clicked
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
            .with_inner_size([1240.0_f32, 740.0_f32])
            .with_min_inner_size([1000.0_f32, 640.0_f32])
            .with_icon(icon),
        ..Default::default()
    };

    eframe::run_native(
        "ATK HUB Reborn",
        options,
        Box::new(|cc| Ok(Box::new(AtkHubRebornApp::new(cc)))),
    )
}
