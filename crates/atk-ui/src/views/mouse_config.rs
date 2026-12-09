use crate::asset_cache::{AssetCache, WALLPAPER_PRESETS};
use crate::mouse_art::{
    draw_atk_callout_pill, draw_battery_icon, draw_dashed_ring, draw_mouse_visual,
    draw_sidebar_icon, draw_wireless_icon,
};
use crate::theme::{
    ACTIVE_BG, ACTIVE_FG, ATK_ORANGE, GLASS_PILL, GLASS_PILL_ACTIVE, GLASS_SIDEBAR, HAIRLINE,
    TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY, flat_section, toggle_switch,
};
use crate::views::ConfigTab;
use atk_core::{AppSettings, DeviceCommand, DeviceSnapshot, DeviceWorker};
use atk_protocol::{DpiStage, LodLevel, MouseSkin, PollingRate, SensorMode};
use egui::{Align2, Color32, CornerRadius, FontId, RichText, Sense, Stroke, pos2, vec2};

pub struct ConfigViewState {
    pub active_tab: ConfigTab,
    pub profile_menu_open: bool,
    pub selected_dpi_stage: u8,
    pub link_xy_dpi: bool,
    pub draft_dpi_x: u16,
    pub draft_dpi_y: u16,
    pub draft_debounce: u8,
    pub draft_win_speed: u32,
    pub draft_win_wheel: u32,
    pub synced_from_hw: bool,
}

impl Default for ConfigViewState {
    fn default() -> Self {
        Self {
            active_tab: ConfigTab::Buttons,
            profile_menu_open: false,
            selected_dpi_stage: 0,
            link_xy_dpi: true,
            draft_dpi_x: 1600,
            draft_dpi_y: 1600,
            draft_debounce: 4,
            draft_win_speed: 10,
            draft_win_wheel: 3,
            synced_from_hw: false,
        }
    }
}

impl ConfigViewState {
    pub fn sync_if_needed(&mut self, snap: &DeviceSnapshot) {
        if !self.synced_from_hw && snap.identity.is_some() {
            self.selected_dpi_stage = snap.config.active_dpi_index;
            if let Some(st) = snap.config.dpi_stages.get(self.selected_dpi_stage as usize) {
                self.draft_dpi_x = st.x_dpi;
                self.draft_dpi_y = st.y_dpi;
            }
            self.draft_debounce = snap.config.debounce_ms;
            self.draft_win_speed = snap.win32.pointer_speed;
            self.draft_win_wheel = snap.win32.wheel_scroll_lines;
            self.synced_from_hw = true;
        }
    }
}

pub fn show_mouse_config(
    ctx: &egui::Context,
    snap: &DeviceSnapshot,
    settings: &mut AppSettings,
    worker: &DeviceWorker,
    state: &mut ConfigViewState,
    assets: &mut AssetCache,
) {
    state.sync_if_needed(snap);
    let mouse_tex = assets.get_or_load_mouse(ctx, settings.skin).cloned();

    // ── Exact ATK HUB Translucent Left Sidebar (198px) ──────────────────────
    egui::SidePanel::left("atk_sidebar")
        .exact_width(198.0_f32)
        .resizable(false)
        .frame(
            egui::Frame::new()
                .fill(GLASS_SIDEBAR)
                .stroke(Stroke::new(1.0_f32, HAIRLINE))
                .inner_margin(egui::Margin::symmetric(12, 12)),
        )
        .show(ctx, |ui| {
            let name = snap
                .identity
                .as_ref()
                .map(|i| i.name.as_str())
                .unwrap_or("ATK A9 Plus NK");

            // Row 1: `37% [battery] [wireless]  >` + `ATK A9 Plus NK`
            let (dev_rect, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), 40.0_f32), Sense::hover());
            let p = ui.painter();
            let pct_str = if snap.battery.online {
                format!("{}%", snap.battery.percent)
            } else {
                "—".to_string()
            };
            p.text(
                pos2(dev_rect.left() + 4.0_f32, dev_rect.top() + 8.0_f32),
                Align2::LEFT_CENTER,
                &pct_str,
                FontId::proportional(12.5_f32),
                TEXT_PRIMARY,
            );
            draw_battery_icon(
                p,
                pos2(dev_rect.left() + 34.0_f32, dev_rect.top() + 3.0_f32),
                snap.battery.percent,
                snap.battery.charging,
                snap.battery.online,
            );
            draw_wireless_icon(
                p,
                pos2(dev_rect.left() + 66.0_f32, dev_rect.top() + 8.0_f32),
                13.0_f32,
                TEXT_SECONDARY,
            );
            p.text(
                pos2(dev_rect.right() - 4.0_f32, dev_rect.center().y),
                Align2::RIGHT_CENTER,
                "›",
                FontId::proportional(16.0_f32),
                TEXT_SECONDARY,
            );
            p.text(
                pos2(dev_rect.left() + 4.0_f32, dev_rect.top() + 28.0_f32),
                Align2::LEFT_CENTER,
                name,
                FontId::proportional(13.0_f32),
                TEXT_PRIMARY,
            );

            draw_hairline(ui);

            // Row 2: `Perfil integrado1  >` (expandable inline selector, zero clunky buttons)
            let (prof_rect, prof_resp) =
                ui.allocate_exact_size(vec2(ui.available_width(), 32.0_f32), Sense::click());
            let p = ui.painter();
            if prof_resp.hovered() {
                p.rect_filled(prof_rect, CornerRadius::same(7), GLASS_PILL);
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            p.text(
                pos2(prof_rect.left() + 4.0_f32, prof_rect.center().y),
                Align2::LEFT_CENTER,
                format!("Perfil integrado{}", snap.config.profile_index + 1),
                FontId::proportional(13.0_f32),
                TEXT_PRIMARY,
            );
            p.text(
                pos2(prof_rect.right() - 4.0_f32, prof_rect.center().y),
                Align2::RIGHT_CENTER,
                if state.profile_menu_open { "⌄" } else { "›" },
                FontId::proportional(16.0_f32),
                TEXT_SECONDARY,
            );
            if prof_resp.clicked() {
                state.profile_menu_open = !state.profile_menu_open;
            }

            if state.profile_menu_open {
                ui.add_space(2.0_f32);
                for idx in 0..4u8 {
                    let active = snap.config.profile_index == idx;
                    let (r, resp) = ui.allocate_exact_size(
                        vec2(ui.available_width(), 26.0_f32),
                        Sense::click(),
                    );
                    if active {
                        ui.painter().rect_filled(r, CornerRadius::same(6), GLASS_PILL_ACTIVE);
                    } else if resp.hovered() {
                        ui.painter().rect_filled(r, CornerRadius::same(6), GLASS_PILL);
                    }
                    ui.painter().text(
                        pos2(r.left() + 14.0_f32, r.center().y),
                        Align2::LEFT_CENTER,
                        format!("Perfil integrado{}", idx + 1),
                        FontId::proportional(12.0_f32),
                        if active { Color32::WHITE } else { TEXT_SECONDARY },
                    );
                    if resp.clicked() {
                        if !active {
                            worker.send(DeviceCommand::SetProfile(idx));
                            state.synced_from_hw = false;
                        }
                        state.profile_menu_open = false;
                    }
                }
            }

            draw_hairline(ui);
            ui.add_space(6.0_f32);

            // Section header
            ui.horizontal(|ui| {
                ui.add_space(4.0_f32);
                ui.label(
                    RichText::new("Configuración del ratón")
                        .size(11.5_f32)
                        .color(TEXT_MUTED),
                );
            });
            ui.add_space(4.0_f32);

            // 8 exact sidebar navigation items with minimalist line icons
            for tab in ConfigTab::ALL {
                let active = state.active_tab == tab;
                let (rect, resp) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 36.0_f32), Sense::click());
                let p = ui.painter();
                if active {
                    p.rect_filled(rect, CornerRadius::same(8), GLASS_PILL_ACTIVE);
                } else if resp.hovered() {
                    p.rect_filled(rect, CornerRadius::same(8), GLASS_PILL);
                }
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                let col = if active { Color32::WHITE } else { TEXT_SECONDARY };
                draw_sidebar_icon(
                    p,
                    pos2(rect.left() + 15.0_f32, rect.center().y),
                    tab,
                    col,
                );
                p.text(
                    pos2(rect.left() + 33.0_f32, rect.center().y),
                    Align2::LEFT_CENTER,
                    tab.label_es(),
                    FontId::proportional(13.0_f32),
                    col,
                );
                if resp.clicked() {
                    state.active_tab = tab;
                }
            }

            // Bottom pinned row matching ATK HUB (`Informar de un error` + sidebar icon)
            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                let (foot_r, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 26.0_f32), Sense::hover());
                let p = ui.painter();
                p.text(
                    pos2(foot_r.left() + 4.0_f32, foot_r.center().y),
                    Align2::LEFT_CENTER,
                    "Informar de un error",
                    FontId::proportional(11.5_f32),
                    TEXT_MUTED,
                );
                // Sidebar collapse rectangle icon on bottom-right
                let ic = egui::Rect::from_center_size(
                    pos2(foot_r.right() - 10.0_f32, foot_r.center().y),
                    vec2(14.0_f32, 12.0_f32),
                );
                let st = Stroke::new(1.2_f32, TEXT_SECONDARY);
                p.rect_stroke(ic, CornerRadius::same(2), st, egui::StrokeKind::Inside);
                p.line_segment(
                    [pos2(ic.left() + 4.5_f32, ic.top()), pos2(ic.left() + 4.5_f32, ic.bottom())],
                    st,
                );
            });
        });

    // ── Main Open Canvas (Zero unnecessary cards!) ──────────────────────────
    egui::CentralPanel::default()
        .frame(egui::Frame::new().fill(Color32::TRANSPARENT))
        .show(ctx, |ui| match state.active_tab {
            ConfigTab::Buttons => show_reassign_open_stage(ui, snap, settings, worker, mouse_tex.as_ref()),
            ConfigTab::Macros => show_macros_view(ui),
            ConfigTab::Dpi => show_dpi_view(ui, snap, worker, state),
            ConfigTab::Performance => show_performance_view(ui, snap, worker),
            ConfigTab::Parameters => show_parameters_view(ui, snap, worker, state),
            ConfigTab::Advanced => show_advanced_view(ui, snap, worker),
            ConfigTab::Profiles => show_profiles_view(ui, snap, worker, state),
            ConfigTab::Other => show_other_view(ui, snap, settings, worker, state),
        });
}

fn draw_hairline(ui: &mut egui::Ui) {
    ui.add_space(4.0_f32);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0_f32), Sense::hover());
    ui.painter()
        .line_segment([r.left_center(), r.right_center()], Stroke::new(1.0_f32, HAIRLINE));
    ui.add_space(4.0_f32);
}

/// Exact 1:1 open stage for `Ajustes de reasignación`:
/// HUGE centered real mouse photo + 6 pinpoint dashed orange rings + floating dark pills
/// + bottom `Restaurar predeterminado` pill. ZERO cards!
fn show_reassign_open_stage(
    ui: &mut egui::Ui,
    snap: &DeviceSnapshot,
    settings: &AppSettings,
    worker: &DeviceWorker,
    mouse_tex: Option<&egui::TextureHandle>,
) {
    let avail = ui.available_rect_before_wrap();
    // Large, commanding mouse proportion matching the ATK HUB screenshot (~61% of canvas height)
    let mouse_h = (avail.height() * 0.61_f32).clamp(350.0_f32, 480.0_f32);
    let mouse_center = pos2(avail.center().x, avail.center().y - 20.0_f32);
    let m = draw_mouse_visual(ui.painter(), mouse_center, mouse_h, settings.skin, mouse_tex);

    let cx = m.center().x;
    let cy = m.center().y;
    let w = m.width();
    let h = m.height();

    // Exact pinpoint button coordinates aligned to the real A9 Plus NK render
    let ring_left = pos2(cx - w * 0.085_f32, cy - h * 0.355_f32);
    let ring_mid = pos2(cx, cy - h * 0.25_f32);
    let ring_right = pos2(cx + w * 0.265_f32, cy - h * 0.115_f32);
    let ring_fwd = pos2(cx - w * 0.365_f32, cy - h * 0.115_f32);
    let ring_back = pos2(cx - w * 0.39_f32, cy + h * 0.015_f32);
    let ring_dpi = pos2(cx + w * 0.195_f32, cy + h * 0.10_f32);

    let r = 10.5_f32;
    for pt in [ring_left, ring_mid, ring_right, ring_fwd, ring_back, ring_dpi] {
        draw_dashed_ring(ui.painter(), pt, r, ATK_ORANGE);
    }

    let b = &snap.config.buttons;
    draw_atk_callout_pill(
        ui.painter(),
        pos2(ring_left.x - 14.0_f32, ring_left.y),
        false,
        118.0_f32,
        "Botón izquierdo",
        b[0].label_es(),
    );
    draw_atk_callout_pill(
        ui.painter(),
        pos2(ring_mid.x + 14.0_f32, ring_mid.y),
        true,
        110.0_f32,
        "Botón central",
        b[2].label_es(),
    );
    draw_atk_callout_pill(
        ui.painter(),
        pos2(ring_right.x + 14.0_f32, ring_right.y),
        true,
        114.0_f32,
        "Botón derecho",
        b[1].label_es(),
    );
    draw_atk_callout_pill(
        ui.painter(),
        pos2(ring_fwd.x - 14.0_f32, ring_fwd.y),
        false,
        84.0_f32,
        "Avanzar",
        b[4].label_es(),
    );
    draw_atk_callout_pill(
        ui.painter(),
        pos2(ring_back.x + 14.0_f32, ring_back.y),
        true,
        74.0_f32,
        "Atrás",
        b[3].label_es(),
    );
    draw_atk_callout_pill(
        ui.painter(),
        pos2(ring_dpi.x + 14.0_f32, ring_dpi.y),
        true,
        104.0_f32,
        "Ciclo de DPI",
        "Ciclo de DPI",
    );

    // Subtle translucent `Restaurar predeterminado` pill at bottom center
    let btn_rect = egui::Rect::from_center_size(
        pos2(avail.center().x, avail.bottom() - 42.0_f32),
        vec2(174.0_f32, 32.0_f32),
    );
    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(btn_rect), |ui| {
        if ui
            .add_sized(
                btn_rect.size(),
                egui::Button::new(
                    RichText::new("Restaurar predeterminado")
                        .size(12.5_f32)
                        .color(TEXT_PRIMARY),
                )
                .fill(GLASS_PILL_ACTIVE)
                .stroke(Stroke::new(1.0_f32, HAIRLINE))
                .corner_radius(CornerRadius::same(6)),
            )
            .clicked()
        {
            worker.send(DeviceCommand::RefreshNow);
        }
    });
}

fn open_content_wrapper(ui: &mut egui::Ui, title: &str, body: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(32, 24))
        .show(ui, |ui| {
            ui.label(
                RichText::new(title)
                    .size(20.0_f32)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.add_space(16.0_f32);
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.set_max_width(720.0_f32);
                body(ui);
            });
        });
}

fn show_performance_view(ui: &mut egui::Ui, snap: &DeviceSnapshot, worker: &DeviceWorker) {
    open_content_wrapper(ui, "Ajustes de rendimiento", |ui| {
        // Polling rate section
        flat_section().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Tasa de sondeo")
                        .size(14.0_f32)
                        .strong()
                        .color(TEXT_PRIMARY),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(snap.config.polling_rate.short_label())
                            .size(13.5_f32)
                            .strong()
                            .color(TEXT_PRIMARY),
                    );
                });
            });
            ui.add_space(10.0_f32);

            let max_rate = snap
                .identity
                .as_ref()
                .map(|i| i.max_polling_rate)
                .unwrap_or(PollingRate::Hz1000);

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0_f32;
                for rate in PollingRate::ALL {
                    let supported = rate <= max_rate;
                    let active = snap.config.polling_rate == rate;
                    let resp = ui.add_enabled(
                        supported && !snap.busy,
                        egui::Button::new(
                            RichText::new(rate.short_label())
                                .size(12.5_f32)
                                .strong()
                                .color(if active {
                                    ACTIVE_FG
                                } else if supported {
                                    TEXT_PRIMARY
                                } else {
                                    TEXT_MUTED
                                }),
                        )
                        .min_size(vec2(78.0_f32, 32.0_f32))
                        .fill(if active { ACTIVE_BG } else { GLASS_PILL })
                        .stroke(Stroke::NONE)
                        .corner_radius(CornerRadius::same(7)),
                    );
                    if resp.clicked() && !active {
                        worker.send(DeviceCommand::SetPollingRate(rate));
                    }
                }
            });
        });

        ui.add_space(14.0_f32);

        // Sensor mode
        flat_section().show(ui, |ui| {
            ui.label(
                RichText::new("Modo de rendimiento del sensor")
                    .size(14.0_f32)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.add_space(10.0_f32);
            for mode in SensorMode::ALL {
                let active = snap.config.sensor_mode == mode;
                let fill = if active { ACTIVE_BG } else { GLASS_PILL };
                let fg = if active { ACTIVE_FG } else { TEXT_PRIMARY };
                let sub = if active {
                    Color32::from_rgb(55, 60, 70)
                } else {
                    TEXT_SECONDARY
                };
                let resp = egui::Frame::new()
                    .fill(fill)
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(egui::Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new(mode.label_es()).size(13.5_f32).strong().color(fg));
                        ui.label(RichText::new(mode.description_es()).size(12.0_f32).color(sub));
                    })
                    .response
                    .interact(Sense::click());
                if resp.clicked() && !active {
                    worker.send(DeviceCommand::SetSensorMode(mode));
                }
                ui.add_space(6.0_f32);
            }
        });
    });
}

fn show_dpi_view(
    ui: &mut egui::Ui,
    snap: &DeviceSnapshot,
    worker: &DeviceWorker,
    state: &mut ConfigViewState,
) {
    open_content_wrapper(ui, "Ajustes de DPI", |ui| {
        flat_section().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("Niveles de DPI ({})", snap.config.dpi_stage_count))
                        .size(14.0_f32)
                        .strong()
                        .color(TEXT_PRIMARY),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("Activo: {} DPI", snap.config.current_dpi))
                            .size(13.5_f32)
                            .strong()
                            .color(TEXT_PRIMARY),
                    );
                });
            });
            ui.add_space(10.0_f32);

            let count = (snap.config.dpi_stage_count as usize)
                .min(snap.config.dpi_stages.len())
                .max(1);

            for idx in 0..count {
                let st = snap.config.dpi_stages[idx];
                let selected = state.selected_dpi_stage as usize == idx;
                let fill = if selected { ACTIVE_BG } else { GLASS_PILL };
                let fg = if selected { ACTIVE_FG } else { TEXT_PRIMARY };
                let resp = egui::Frame::new()
                    .fill(fill)
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(12, 9))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let [r, g, b] = st.color_rgb;
                            let (dot, _) =
                                ui.allocate_exact_size(vec2(12.0_f32, 12.0_f32), Sense::hover());
                            ui.painter()
                                .circle_filled(dot.center(), 5.0_f32, Color32::from_rgb(r, g, b));
                            ui.label(
                                RichText::new(format!("Nivel {}", idx + 1))
                                    .size(13.0_f32)
                                    .strong()
                                    .color(fg),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(
                                    RichText::new(format!("{} DPI", st.x_dpi))
                                        .size(13.5_f32)
                                        .strong()
                                        .color(fg),
                                );
                            });
                        });
                    })
                    .response
                    .interact(Sense::click());
                if resp.clicked() {
                    state.selected_dpi_stage = idx as u8;
                    state.draft_dpi_x = st.x_dpi;
                    state.draft_dpi_y = st.y_dpi;
                }
                ui.add_space(4.0_f32);
            }
        });

        ui.add_space(14.0_f32);

        flat_section().show(ui, |ui| {
            let idx = (state.selected_dpi_stage as usize)
                .min(snap.config.dpi_stages.len().saturating_sub(1));
            let cur_color = snap
                .config
                .dpi_stages
                .get(idx)
                .map(|s| s.color_rgb)
                .unwrap_or([249, 115, 22]);

            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("Editar Nivel {}", idx + 1))
                        .size(14.0_f32)
                        .strong()
                        .color(TEXT_PRIMARY),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.checkbox(&mut state.link_xy_dpi, "Vincular ejes X/Y");
                });
            });
            ui.add_space(8.0_f32);

            ui.horizontal(|ui| {
                ui.label(RichText::new("DPI X").size(12.5_f32).color(TEXT_SECONDARY));
                let resp = ui.add(
                    egui::Slider::new(&mut state.draft_dpi_x, 50..=26000)
                        .step_by(50.0)
                        .suffix(" DPI"),
                );
                if resp.changed() && state.link_xy_dpi {
                    state.draft_dpi_y = state.draft_dpi_x;
                }
            });
            if !state.link_xy_dpi {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("DPI Y").size(12.5_f32).color(TEXT_SECONDARY));
                    ui.add(
                        egui::Slider::new(&mut state.draft_dpi_y, 50..=26000)
                            .step_by(50.0)
                            .suffix(" DPI"),
                    );
                });
            }

            ui.add_space(8.0_f32);
            ui.horizontal(|ui| {
                for preset in [400u16, 800, 1600, 3200, 6400] {
                    if ui
                        .add(
                            egui::Button::new(RichText::new(format!("{preset}")).size(12.0_f32))
                                .fill(GLASS_PILL)
                                .stroke(Stroke::NONE)
                                .corner_radius(CornerRadius::same(6)),
                        )
                        .clicked()
                    {
                        state.draft_dpi_x = preset;
                        if state.link_xy_dpi {
                            state.draft_dpi_y = preset;
                        }
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add_enabled(
                            !snap.busy,
                            egui::Button::new(
                                RichText::new("Aplicar DPI")
                                    .size(12.5_f32)
                                    .strong()
                                    .color(ACTIVE_FG),
                            )
                            .fill(ACTIVE_BG)
                            .stroke(Stroke::NONE)
                            .corner_radius(CornerRadius::same(7)),
                        )
                        .clicked()
                    {
                        worker.send(DeviceCommand::SetDpiStage(DpiStage {
                            index: idx as u8,
                            x_dpi: state.draft_dpi_x,
                            y_dpi: if state.link_xy_dpi {
                                state.draft_dpi_x
                            } else {
                                state.draft_dpi_y
                            },
                            color_rgb: cur_color,
                            enabled: true,
                        }));
                    }
                });
            });
        });
    });
}

fn show_parameters_view(
    ui: &mut egui::Ui,
    snap: &DeviceSnapshot,
    worker: &DeviceWorker,
    state: &mut ConfigViewState,
) {
    open_content_wrapper(ui, "Ajustes de parámetros", |ui| {
        flat_section().show(ui, |ui| {
            ui.label(
                RichText::new("Altura de despegue (LOD)")
                    .size(14.0_f32)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.add_space(8.0_f32);
            ui.horizontal(|ui| {
                for lod in LodLevel::ALL {
                    let active = snap.config.lod == lod;
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(lod.label_es())
                                    .size(12.5_f32)
                                    .strong()
                                    .color(if active { ACTIVE_FG } else { TEXT_PRIMARY }),
                            )
                            .min_size(vec2(140.0_f32, 34.0_f32))
                            .fill(if active { ACTIVE_BG } else { GLASS_PILL })
                            .stroke(Stroke::NONE)
                            .corner_radius(CornerRadius::same(7)),
                        )
                        .clicked()
                        && !active
                    {
                        worker.send(DeviceCommand::SetLod(lod));
                    }
                }
            });
        });

        ui.add_space(14.0_f32);

        flat_section().show(ui, |ui| {
            let mut ms = snap.config.motion_sync;
            setting_toggle_row(
                ui,
                "Motion Sync",
                "Sincroniza las lecturas del sensor con los intervalos USB.",
                &mut ms,
            );
            if ms != snap.config.motion_sync {
                worker.send(DeviceCommand::SetMotionSync(ms));
            }
            draw_hairline(ui);

            let mut rc = snap.config.ripple_control;
            setting_toggle_row(
                ui,
                "Control de ondulación (Ripple)",
                "Suaviza el temblor a valores de DPI muy altos.",
                &mut rc,
            );
            if rc != snap.config.ripple_control {
                worker.send(DeviceCommand::SetRippleControl(rc));
            }
            draw_hairline(ui);

            let mut lc = snap.config.linear_correction;
            setting_toggle_row(
                ui,
                "Ajuste de ángulo (Angle Snapping)",
                "Corrige ligeras desviaciones al trazar líneas rectas.",
                &mut lc,
            );
            if lc != snap.config.linear_correction {
                worker.send(DeviceCommand::SetLinearCorrection(lc));
            }
        });

        ui.add_space(14.0_f32);

        flat_section().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Tiempo antirrebote (Debounce)")
                        .size(14.0_f32)
                        .strong()
                        .color(TEXT_PRIMARY),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{} ms", snap.config.debounce_ms))
                            .size(13.0_f32)
                            .strong()
                            .color(TEXT_PRIMARY),
                    );
                });
            });
            ui.add_space(6.0_f32);
            let resp = ui.add(egui::Slider::new(&mut state.draft_debounce, 0..=20).suffix(" ms"));
            if resp.drag_stopped()
                || (resp.lost_focus() && state.draft_debounce != snap.config.debounce_ms)
            {
                worker.send(DeviceCommand::SetDebounceMs(state.draft_debounce));
            }

            draw_hairline(ui);

            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Tiempo de suspensión del sensor")
                        .size(14.0_f32)
                        .strong()
                        .color(TEXT_PRIMARY),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format_sleep_time(snap.config.sensor_sleep_sec))
                            .size(13.0_f32)
                            .strong()
                            .color(TEXT_PRIMARY),
                    );
                });
            });
            ui.add_space(8.0_f32);
            ui.horizontal_wrapped(|ui| {
                for &(sec, label) in &[
                    (30u16, "30 s"),
                    (60, "1 min"),
                    (120, "2 min"),
                    (300, "5 min"),
                    (600, "10 min"),
                    (1800, "30 min"),
                ] {
                    let active = snap.config.sensor_sleep_sec == sec;
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(label)
                                    .size(12.5_f32)
                                    .color(if active { ACTIVE_FG } else { TEXT_PRIMARY }),
                            )
                            .fill(if active { ACTIVE_BG } else { GLASS_PILL })
                            .stroke(Stroke::NONE)
                            .corner_radius(CornerRadius::same(7)),
                        )
                        .clicked()
                        && !active
                    {
                        worker.send(DeviceCommand::SetSleepTimeSec(sec));
                    }
                }
            });
        });
    });
}

fn show_advanced_view(ui: &mut egui::Ui, snap: &DeviceSnapshot, worker: &DeviceWorker) {
    open_content_wrapper(ui, "Ajustes avanzados", |ui| {
        flat_section().show(ui, |ui| {
            ui.label(
                RichText::new("Sincronización y diagnóstico del receptor")
                    .size(14.0_f32)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.add_space(8.0_f32);
            if let Some(id) = &snap.identity {
                kv_row(ui, "Modelo detectado", &id.name);
                kv_row(ui, "Tipo de conexión", id.connection.label_es());
                kv_row(ui, "Tasa máxima del receptor", id.max_polling_rate.short_label());
                kv_row(ui, "VID / PID", &format!("{:04X}:{:04X}", id.vid, id.pid));
                kv_row(ui, "CID / MID", &format!("{} / {}", id.cid, id.mid));
                kv_row(ui, "Firmware del ratón", &snap.config.mouse_firmware);
                kv_row(ui, "Firmware del receptor", &snap.config.dongle_firmware);
            }
            ui.add_space(10.0_f32);
            if ui
                .add(
                    egui::Button::new(RichText::new("Forzar lectura completa del ratón").size(12.5_f32))
                        .fill(GLASS_PILL_ACTIVE)
                        .stroke(Stroke::NONE)
                        .corner_radius(CornerRadius::same(7)),
                )
                .clicked()
            {
                worker.send(DeviceCommand::RefreshNow);
            }
        });
    });
}

fn show_profiles_view(
    ui: &mut egui::Ui,
    snap: &DeviceSnapshot,
    worker: &DeviceWorker,
    state: &mut ConfigViewState,
) {
    open_content_wrapper(ui, "Gestión de perfiles", |ui| {
        flat_section().show(ui, |ui| {
            ui.label(
                RichText::new("Perfiles integrados en memoria del ratón")
                    .size(14.0_f32)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.add_space(10.0_f32);
            for idx in 0..4u8 {
                let active = snap.config.profile_index == idx;
                let resp = egui::Frame::new()
                    .fill(if active { ACTIVE_BG } else { GLASS_PILL })
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(14, 11))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("Perfil integrado{}", idx + 1))
                                    .size(13.5_f32)
                                    .strong()
                                    .color(if active { ACTIVE_FG } else { TEXT_PRIMARY }),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(
                                    RichText::new(if active { "Activo" } else { "Activar" })
                                        .size(12.0_f32)
                                        .color(if active { ACTIVE_FG } else { TEXT_SECONDARY }),
                                );
                            });
                        });
                    })
                    .response
                    .interact(Sense::click());
                if resp.clicked() && !active {
                    worker.send(DeviceCommand::SetProfile(idx));
                    state.synced_from_hw = false;
                }
                ui.add_space(6.0_f32);
            }
        });
    });
}

fn show_macros_view(ui: &mut egui::Ui) {
    open_content_wrapper(ui, "Ajustes de macros", |ui| {
        flat_section().show(ui, |ui| {
            ui.label(
                RichText::new("Editor de macros nativo")
                    .size(14.0_f32)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.add_space(6.0_f32);
            ui.label(
                RichText::new("Aquí se integrará la grabación y edición de macros de teclado/ratón con tiempos en milisegundos.")
                    .size(12.5_f32)
                    .color(TEXT_SECONDARY),
            );
        });
    });
}

fn show_other_view(
    ui: &mut egui::Ui,
    snap: &DeviceSnapshot,
    settings: &mut AppSettings,
    worker: &DeviceWorker,
    state: &mut ConfigViewState,
) {
    open_content_wrapper(ui, "Otros ajustes", |ui| {
        flat_section().show(ui, |ui| {
            ui.label(
                RichText::new("Ajustes del ratón en Windows")
                    .size(14.0_f32)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.add_space(10.0_f32);

            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Velocidad del puntero")
                        .size(13.0_f32)
                        .color(TEXT_SECONDARY),
                );
                let resp = ui.add(egui::Slider::new(&mut state.draft_win_speed, 1..=20));
                if resp.drag_stopped() && state.draft_win_speed != snap.win32.pointer_speed {
                    worker.send(DeviceCommand::SetWin32PointerSpeed(state.draft_win_speed));
                }
            });

            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Líneas por giro de rueda")
                        .size(13.0_f32)
                        .color(TEXT_SECONDARY),
                );
                let resp = ui.add(egui::Slider::new(&mut state.draft_win_wheel, 1..=20));
                if resp.drag_stopped() && state.draft_win_wheel != snap.win32.wheel_scroll_lines {
                    worker.send(DeviceCommand::SetWin32WheelLines(state.draft_win_wheel));
                }
            });

            draw_hairline(ui);

            let mut epp = snap.win32.enhance_pointer_precision;
            setting_toggle_row(
                ui,
                "Mejorar precisión del puntero",
                "Aceleración de Windows (recomendado desactivar para gaming).",
                &mut epp,
            );
            if epp != snap.win32.enhance_pointer_precision {
                worker.send(DeviceCommand::SetWin32EnhancePrecision(epp));
            }
        });

        ui.add_space(14.0_f32);

        flat_section().show(ui, |ui| {
            ui.label(
                RichText::new("Apariencia y fondo de pantalla")
                    .size(14.0_f32)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.add_space(10.0_f32);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Color del ratón:").size(12.5_f32).color(TEXT_SECONDARY));
                for skin in MouseSkin::ALL {
                    let active = settings.skin == skin;
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(skin.label_es())
                                    .size(12.5_f32)
                                    .color(if active { ACTIVE_FG } else { TEXT_PRIMARY }),
                            )
                            .fill(if active { ACTIVE_BG } else { GLASS_PILL })
                            .stroke(Stroke::NONE)
                            .corner_radius(CornerRadius::same(7)),
                        )
                        .clicked()
                    {
                        settings.skin = skin;
                        settings.save();
                    }
                }
            });

            draw_hairline(ui);
            ui.label(RichText::new("Fondo de la aplicación:").size(12.5_f32).color(TEXT_SECONDARY));
            ui.add_space(6.0_f32);
            ui.horizontal_wrapped(|ui| {
                for wp in WALLPAPER_PRESETS {
                    let active = settings.wallpaper_id == wp.id;
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(wp.label_es)
                                    .size(12.0_f32)
                                    .color(if active { ACTIVE_FG } else { TEXT_PRIMARY }),
                            )
                            .fill(if active { ACTIVE_BG } else { GLASS_PILL })
                            .stroke(Stroke::NONE)
                            .corner_radius(CornerRadius::same(7)),
                        )
                        .clicked()
                    {
                        settings.wallpaper_id = wp.id.to_string();
                        settings.save();
                    }
                }
                if ui
                    .add(
                        egui::Button::new(RichText::new("Elegir imagen local…").size(12.0_f32))
                            .fill(GLASS_PILL_ACTIVE)
                            .stroke(Stroke::NONE)
                            .corner_radius(CornerRadius::same(7)),
                    )
                    .clicked()
                {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("Imágenes", &["png", "jpg", "jpeg", "webp"])
                        .pick_file()
                    {
                        settings.wallpaper_id = "custom".to_string();
                        settings.custom_wallpaper_path = Some(path.to_string_lossy().into_owned());
                        settings.save();
                    }
                }
            });
        });
    });
}

fn setting_toggle_row(ui: &mut egui::Ui, title: &str, subtitle: &str, value: &mut bool) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.set_max_width(ui.available_width() - 54.0_f32);
            ui.label(
                RichText::new(title)
                    .size(13.5_f32)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.label(RichText::new(subtitle).size(12.0_f32).color(TEXT_SECONDARY));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            toggle_switch(ui, value);
        });
    });
}

fn kv_row(ui: &mut egui::Ui, key: &str, val: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(key).size(12.5_f32).color(TEXT_SECONDARY));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(val)
                    .size(12.5_f32)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
        });
    });
}

fn format_sleep_time(sec: u16) -> String {
    if sec < 60 {
        format!("{sec} s")
    } else {
        format!("{} min", sec / 60)
    }
}
