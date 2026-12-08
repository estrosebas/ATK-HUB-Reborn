use crate::asset_cache::MouseTextureCache;
use crate::mouse_art::{
    draw_atk_callout_pill, draw_battery_icon, draw_dashed_ring, draw_mouse_visual,
    draw_wireless_icon,
};
use crate::theme::{
    ACTIVE_BG, ACTIVE_FG, ATK_ORANGE, BG_CANVAS, BG_ELEVATED, BG_SIDEBAR, BORDER_SUBTLE,
    TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY, card_frame, toggle_switch,
};
use crate::views::ConfigTab;
use atk_core::{AppSettings, DeviceCommand, DeviceSnapshot, DeviceWorker};
use atk_protocol::{DpiStage, LodLevel, MouseSkin, PollingRate, SensorMode};
use egui::{Align2, Color32, CornerRadius, FontId, RichText, Stroke, pos2, vec2};

pub struct ConfigViewState {
    pub active_tab: ConfigTab,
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
    textures: &mut MouseTextureCache,
) {
    state.sync_if_needed(snap);
    let mouse_tex = textures.get_or_load(ctx, settings.skin).cloned();

    // ── Left Sidebar (clean neutral ATK HUB style) ──────────────────────────
    egui::SidePanel::left("atk_sidebar")
        .exact_width(228.0_f32)
        .resizable(false)
        .frame(
            egui::Frame::new()
                .fill(BG_SIDEBAR)
                .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                .inner_margin(egui::Margin::same(16)),
        )
        .show(ctx, |ui| {
            let name = snap
                .identity
                .as_ref()
                .map(|i| i.name.as_str())
                .unwrap_or("ATK A9 Plus NK");

            ui.label(
                RichText::new(name)
                    .size(17.5_f32)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.add_space(6.0_f32);

            let (row_rect, _) =
                ui.allocate_exact_size(vec2(196.0_f32, 18.0_f32), egui::Sense::hover());
            let p = ui.painter();
            draw_wireless_icon(
                p,
                pos2(row_rect.left() + 7.0_f32, row_rect.center().y),
                14.0_f32,
                TEXT_SECONDARY,
            );
            draw_battery_icon(
                p,
                pos2(row_rect.left() + 24.0_f32, row_rect.center().y - 5.5_f32),
                snap.battery.percent,
                snap.battery.charging,
                snap.battery.online,
            );
            let bat_label = if snap.battery.online {
                format!("{}% · {}", snap.battery.percent, snap.config.polling_rate.short_label())
            } else {
                "En suspensión".to_string()
            };
            p.text(
                pos2(row_rect.left() + 54.0_f32, row_rect.center().y),
                Align2::LEFT_CENTER,
                bat_label,
                FontId::proportional(12.5_f32),
                TEXT_SECONDARY,
            );

            ui.add_space(12.0_f32);
            ui.separator();
            ui.add_space(10.0_f32);

            // On-board profile selector (Perfil integrado 1..4)
            ui.label(RichText::new("Perfil integrado").size(12.0_f32).color(TEXT_MUTED));
            ui.add_space(6.0_f32);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0_f32;
                for idx in 0..4u8 {
                    let active = snap.config.profile_index == idx;
                    let btn = egui::Button::new(
                        RichText::new(format!("P{}", idx + 1))
                            .size(12.5_f32)
                            .strong()
                            .color(if active { ACTIVE_FG } else { TEXT_SECONDARY }),
                    )
                    .fill(if active { ACTIVE_BG } else { BG_ELEVATED })
                    .stroke(Stroke::NONE)
                    .corner_radius(CornerRadius::same(7));

                    if ui.add_sized(vec2(44.0_f32, 30.0_f32), btn).clicked() && !active {
                        worker.send(DeviceCommand::SetProfile(idx));
                        state.synced_from_hw = false;
                    }
                }
            });

            ui.add_space(18.0_f32);

            for tab in ConfigTab::ALL {
                let active = state.active_tab == tab;
                let fill = if active {
                    BG_ELEVATED
                } else {
                    Color32::TRANSPARENT
                };
                let text_col = if active { Color32::WHITE } else { TEXT_SECONDARY };

                let resp = ui.add_sized(
                    vec2(ui.available_width(), 38.0_f32),
                    egui::Button::new(
                        RichText::new(tab.label_es())
                            .size(13.5_f32)
                            .color(text_col),
                    )
                    .fill(fill)
                    .stroke(Stroke::NONE)
                    .corner_radius(CornerRadius::same(8)),
                );
                if resp.clicked() {
                    state.active_tab = tab;
                }
            }

            ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                ui.label(
                    RichText::new(format!(
                        "Ratón {} · Receptor {}",
                        snap.config.mouse_firmware, snap.config.dongle_firmware
                    ))
                    .size(11.5_f32)
                    .color(TEXT_MUTED),
                );
            });
        });

    // ── Right Settings Panel ────────────────────────────────────────────────
    egui::SidePanel::right("atk_right_panel")
        .exact_width(372.0_f32)
        .resizable(false)
        .frame(
            egui::Frame::new()
                .fill(BG_CANVAS)
                .inner_margin(egui::Margin::same(16)),
        )
        .show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| match state.active_tab {
                ConfigTab::Performance => show_performance_panel(ui, snap, worker),
                ConfigTab::Dpi => show_dpi_panel(ui, snap, worker, state),
                ConfigTab::Parameters => show_parameters_panel(ui, snap, worker, state),
                ConfigTab::Buttons => show_buttons_panel(ui, snap),
                ConfigTab::Other => show_other_panel(ui, snap, settings, worker, state),
            });
        });

    // ── Center Stage (Real Mouse Photo + Button Rings + Polling Bar) ────────
    egui::CentralPanel::default()
        .frame(
            egui::Frame::new()
                .fill(BG_CANVAS)
                .inner_margin(egui::Margin::same(20)),
        )
        .show(ctx, |ui| {
            let avail = ui.available_rect_before_wrap();
            let mouse_center = pos2(avail.center().x, avail.center().y - 38.0_f32);
            let mouse_rect = draw_mouse_visual(
                ui.painter(),
                mouse_center,
                340.0_f32,
                settings.skin,
                mouse_tex.as_ref(),
            );

            // Exact ATK HUB dashed orange rings & floating dark pills on Buttons tab
            if state.active_tab == ConfigTab::Buttons {
                draw_atk_button_overlay(ui.painter(), mouse_rect, &snap.config.buttons);
            }

            // Sleek bottom Polling Rate bar
            let bar_w = (avail.width() - 20.0_f32).min(510.0_f32);
            let bar_rect = egui::Rect::from_center_size(
                pos2(avail.center().x, avail.bottom() - 42.0_f32),
                vec2(bar_w, 68.0_f32),
            );
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(bar_rect), |ui| {
                card_frame()
                    .inner_margin(egui::Margin::symmetric(14, 10))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("Tasa de sondeo")
                                    .size(12.5_f32)
                                    .strong()
                                    .color(TEXT_PRIMARY),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        RichText::new(snap.config.polling_rate.short_label())
                                            .size(12.5_f32)
                                            .strong()
                                            .color(TEXT_PRIMARY),
                                    );
                                },
                            );
                        });
                        ui.add_space(6.0_f32);

                        let max_rate = snap
                            .identity
                            .as_ref()
                            .map(|i| i.max_polling_rate)
                            .unwrap_or(PollingRate::Hz1000);

                        ui.horizontal(|ui| {
                            let count = PollingRate::ALL.len() as f32;
                            let btn_w = ((ui.available_width() - (count - 1.0_f32) * 4.0_f32)
                                / count)
                                .max(48.0_f32);
                            ui.spacing_mut().item_spacing.x = 4.0_f32;
                            for rate in PollingRate::ALL {
                                let supported = rate <= max_rate;
                                let active = snap.config.polling_rate == rate;
                                let label = match rate {
                                    PollingRate::Hz125 => "125",
                                    PollingRate::Hz250 => "250",
                                    PollingRate::Hz500 => "500",
                                    PollingRate::Hz1000 => "1K",
                                    PollingRate::Hz2000 => "2K",
                                    PollingRate::Hz4000 => "4K",
                                    PollingRate::Hz8000 => "8K",
                                };
                                let resp = ui.add_enabled(
                                    supported && !snap.busy,
                                    egui::Button::new(
                                        RichText::new(label)
                                            .size(12.0_f32)
                                            .strong()
                                            .color(if active {
                                                ACTIVE_FG
                                            } else if supported {
                                                TEXT_SECONDARY
                                            } else {
                                                Color32::from_gray(64)
                                            }),
                                    )
                                    .min_size(vec2(btn_w, 26.0_f32))
                                    .fill(if active { ACTIVE_BG } else { BG_ELEVATED })
                                    .stroke(Stroke::NONE)
                                    .corner_radius(CornerRadius::same(6)),
                                );
                                if resp.clicked() && !active {
                                    worker.send(DeviceCommand::SetPollingRate(rate));
                                }
                            }
                        });
                    });
            });
        });
}

/// Replicates the exact ATK HUB button overlay from the user's screenshot:
/// dashed orange rings directly on each button + clean translucent dark floating cards.
fn draw_atk_button_overlay(
    painter: &egui::Painter,
    m: egui::Rect,
    buttons: &[atk_protocol::MouseButtonType; 5],
) {
    let cx = m.center().x;
    let cy = m.center().y;
    let w = m.width();
    let h = m.height();

    // Exact button target points relative to the A9 top-down render
    let ring_left = pos2(cx - w * 0.08_f32, cy - h * 0.37_f32);
    let ring_mid = pos2(cx, cy - h * 0.27_f32);
    let ring_right = pos2(cx + w * 0.27_f32, cy - h * 0.13_f32);
    let ring_fwd = pos2(cx - w * 0.36_f32, cy - h * 0.13_f32);
    let ring_back = pos2(cx - w * 0.39_f32, cy + h * 0.01_f32);
    let ring_dpi = pos2(cx + w * 0.21_f32, cy + h * 0.09_f32);

    let r = 11.5_f32;
    for pt in [ring_left, ring_mid, ring_right, ring_fwd, ring_back, ring_dpi] {
        draw_dashed_ring(painter, pt, r, ATK_ORANGE);
    }

    draw_atk_callout_pill(
        painter,
        pos2(ring_left.x - 16.0_f32, ring_left.y),
        false,
        "Botón izquierdo",
        buttons[0].label_es(),
    );
    draw_atk_callout_pill(
        painter,
        pos2(ring_mid.x + 16.0_f32, ring_mid.y),
        true,
        "Botón central",
        buttons[2].label_es(),
    );
    draw_atk_callout_pill(
        painter,
        pos2(ring_right.x + 16.0_f32, ring_right.y),
        true,
        "Botón derecho",
        buttons[1].label_es(),
    );
    draw_atk_callout_pill(
        painter,
        pos2(ring_fwd.x - 16.0_f32, ring_fwd.y),
        false,
        "Avanzar",
        buttons[4].label_es(),
    );
    draw_atk_callout_pill(
        painter,
        pos2(ring_back.x + 16.0_f32, ring_back.y),
        true,
        "Atrás",
        buttons[3].label_es(),
    );
    draw_atk_callout_pill(
        painter,
        pos2(ring_dpi.x + 16.0_f32, ring_dpi.y),
        true,
        "Ciclo de DPI",
        "Ciclo de DPI",
    );
}

fn show_performance_panel(ui: &mut egui::Ui, snap: &DeviceSnapshot, worker: &DeviceWorker) {
    ui.label(
        RichText::new("Ajustes de rendimiento")
            .size(17.5_f32)
            .strong()
            .color(TEXT_PRIMARY),
    );
    ui.add_space(12.0_f32);

    card_frame().show(ui, |ui| {
        ui.label(
            RichText::new("Modo de rendimiento del sensor")
                .size(13.5_f32)
                .strong()
                .color(TEXT_PRIMARY),
        );
        ui.add_space(10.0_f32);

        for mode in SensorMode::ALL {
            let active = snap.config.sensor_mode == mode;
            let fill = if active { ACTIVE_BG } else { BG_ELEVATED };
            let title_col = if active { ACTIVE_FG } else { TEXT_PRIMARY };
            let desc_col = if active {
                Color32::from_rgb(55, 60, 70)
            } else {
                TEXT_SECONDARY
            };

            let resp = egui::Frame::new()
                .fill(fill)
                .stroke(Stroke::NONE)
                .corner_radius(CornerRadius::same(10))
                .inner_margin(egui::Margin::same(12))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(mode.label_es()).size(13.5_f32).strong().color(title_col));
                    ui.add_space(2.0_f32);
                    ui.label(RichText::new(mode.description_es()).size(12.0_f32).color(desc_col));
                })
                .response
                .interact(egui::Sense::click());

            if resp.clicked() && !active {
                worker.send(DeviceCommand::SetSensorMode(mode));
            }
            ui.add_space(6.0_f32);
        }
    });

    ui.add_space(12.0_f32);

    card_frame().show(ui, |ui| {
        ui.label(
            RichText::new("Altura de despegue (LOD)")
                .size(13.5_f32)
                .strong()
                .color(TEXT_PRIMARY),
        );
        ui.label(
            RichText::new("Distancia a la que el sensor deja de rastrear al levantar el ratón.")
                .size(12.0_f32)
                .color(TEXT_SECONDARY),
        );
        ui.add_space(10.0_f32);

        ui.horizontal(|ui| {
            let w = (ui.available_width() - 12.0_f32) / 3.0_f32;
            ui.spacing_mut().item_spacing.x = 6.0_f32;
            for lod in LodLevel::ALL {
                let active = snap.config.lod == lod;
                let resp = ui.add_sized(
                    vec2(w, 34.0_f32),
                    egui::Button::new(
                        RichText::new(lod.label_es())
                            .size(12.0_f32)
                            .strong()
                            .color(if active { ACTIVE_FG } else { TEXT_PRIMARY }),
                    )
                    .fill(if active { ACTIVE_BG } else { BG_ELEVATED })
                    .stroke(Stroke::NONE)
                    .corner_radius(CornerRadius::same(8)),
                );
                if resp.clicked() && !active {
                    worker.send(DeviceCommand::SetLod(lod));
                }
            }
        });
    });
}

fn show_dpi_panel(
    ui: &mut egui::Ui,
    snap: &DeviceSnapshot,
    worker: &DeviceWorker,
    state: &mut ConfigViewState,
) {
    ui.label(
        RichText::new("Ajustes de DPI")
            .size(17.5_f32)
            .strong()
            .color(TEXT_PRIMARY),
    );
    ui.add_space(12.0_f32);

    card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("Niveles activos: {}", snap.config.dpi_stage_count))
                    .size(13.5_f32)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("{} DPI", snap.config.current_dpi))
                        .size(13.0_f32)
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
            let fill = if selected { ACTIVE_BG } else { BG_ELEVATED };
            let fg = if selected { ACTIVE_FG } else { TEXT_PRIMARY };

            let resp = egui::Frame::new()
                .fill(fill)
                .stroke(Stroke::NONE)
                .corner_radius(CornerRadius::same(8))
                .inner_margin(egui::Margin::symmetric(12, 9))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let [r, g, b] = st.color_rgb;
                        let (dot_rect, _) =
                            ui.allocate_exact_size(vec2(12.0_f32, 12.0_f32), egui::Sense::hover());
                        ui.painter().circle_filled(
                            dot_rect.center(),
                            5.0_f32,
                            Color32::from_rgb(r, g, b),
                        );
                        ui.label(RichText::new(format!("Nivel {}", idx + 1)).size(13.0_f32).strong().color(fg));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(RichText::new(format!("{} DPI", st.x_dpi)).size(13.5_f32).strong().color(fg));
                        });
                    });
                })
                .response
                .interact(egui::Sense::click());

            if resp.clicked() {
                state.selected_dpi_stage = idx as u8;
                state.draft_dpi_x = st.x_dpi;
                state.draft_dpi_y = st.y_dpi;
            }
            ui.add_space(4.0_f32);
        }
    });

    ui.add_space(12.0_f32);

    card_frame().show(ui, |ui| {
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
                    .size(13.5_f32)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.checkbox(&mut state.link_xy_dpi, "Vincular X/Y");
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
                        egui::Button::new(RichText::new(format!("{preset}")).size(11.5_f32))
                            .fill(BG_ELEVATED)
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
        });

        ui.add_space(10.0_f32);
        if ui
            .add_enabled(
                !snap.busy,
                egui::Button::new(
                    RichText::new("Aplicar y activar")
                        .size(13.0_f32)
                        .strong()
                        .color(ACTIVE_FG),
                )
                .min_size(vec2(ui.available_width(), 34.0_f32))
                .fill(ACTIVE_BG)
                .stroke(Stroke::NONE)
                .corner_radius(CornerRadius::same(8)),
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
}

fn show_parameters_panel(
    ui: &mut egui::Ui,
    snap: &DeviceSnapshot,
    worker: &DeviceWorker,
    state: &mut ConfigViewState,
) {
    ui.label(
        RichText::new("Ajustes de parámetros")
            .size(17.5_f32)
            .strong()
            .color(TEXT_PRIMARY),
    );
    ui.add_space(12.0_f32);

    card_frame().show(ui, |ui| {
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

        ui.separator();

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

        ui.separator();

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

    ui.add_space(12.0_f32);

    card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Tiempo antirrebote (Debounce)")
                    .size(13.5_f32)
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
    });

    ui.add_space(12.0_f32);

    card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Tiempo de suspensión del sensor")
                    .size(13.5_f32)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(format_sleep_time(snap.config.sensor_sleep_sec))
                        .size(12.5_f32)
                        .strong()
                        .color(TEXT_PRIMARY),
                );
            });
        });
        ui.add_space(8.0_f32);
        let presets: &[(u16, &str)] = &[
            (30, "30 s"),
            (60, "1 min"),
            (120, "2 min"),
            (300, "5 min"),
            (600, "10 min"),
            (1800, "30 min"),
        ];
        ui.horizontal_wrapped(|ui| {
            for &(sec, label) in presets {
                let active = snap.config.sensor_sleep_sec == sec;
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new(label)
                                .size(12.0_f32)
                                .color(if active { ACTIVE_FG } else { TEXT_PRIMARY }),
                        )
                        .fill(if active { ACTIVE_BG } else { BG_ELEVATED })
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
}

fn show_buttons_panel(ui: &mut egui::Ui, snap: &DeviceSnapshot) {
    ui.label(
        RichText::new("Ajustes de reasignación")
            .size(17.5_f32)
            .strong()
            .color(TEXT_PRIMARY),
    );
    ui.add_space(12.0_f32);

    card_frame().show(ui, |ui| {
        ui.label(
            RichText::new("Asignación actual del ratón")
                .size(13.5_f32)
                .strong()
                .color(TEXT_PRIMARY),
        );
        ui.add_space(8.0_f32);

        let names = [
            "Botón izquierdo",
            "Botón derecho",
            "Botón central",
            "Atrás",
            "Avanzar",
        ];
        for (i, label) in names.iter().enumerate() {
            egui::Frame::new()
                .fill(BG_ELEVATED)
                .stroke(Stroke::NONE)
                .corner_radius(CornerRadius::same(8))
                .inner_margin(egui::Margin::symmetric(12, 9))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(*label).size(13.0_f32).color(TEXT_SECONDARY));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new(snap.config.buttons[i].label_es())
                                    .size(13.0_f32)
                                    .strong()
                                    .color(TEXT_PRIMARY),
                            );
                        });
                    });
                });
            ui.add_space(4.0_f32);
        }
    });
}

fn show_other_panel(
    ui: &mut egui::Ui,
    snap: &DeviceSnapshot,
    settings: &mut AppSettings,
    worker: &DeviceWorker,
    state: &mut ConfigViewState,
) {
    ui.label(
        RichText::new("Otros ajustes")
            .size(17.5_f32)
            .strong()
            .color(TEXT_PRIMARY),
    );
    ui.add_space(12.0_f32);

    card_frame().show(ui, |ui| {
        ui.label(
            RichText::new("Ajustes del ratón en Windows")
                .size(13.5_f32)
                .strong()
                .color(TEXT_PRIMARY),
        );
        ui.add_space(8.0_f32);

        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Velocidad del puntero")
                    .size(12.5_f32)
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
                    .size(12.5_f32)
                    .color(TEXT_SECONDARY),
            );
            let resp = ui.add(egui::Slider::new(&mut state.draft_win_wheel, 1..=20));
            if resp.drag_stopped() && state.draft_win_wheel != snap.win32.wheel_scroll_lines {
                worker.send(DeviceCommand::SetWin32WheelLines(state.draft_win_wheel));
            }
        });

        ui.add_space(4.0_f32);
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

    ui.add_space(12.0_f32);

    card_frame().show(ui, |ui| {
        ui.label(
            RichText::new("Color del dispositivo")
                .size(13.5_f32)
                .strong()
                .color(TEXT_PRIMARY),
        );
        ui.add_space(8.0_f32);
        ui.horizontal(|ui| {
            for skin in MouseSkin::ALL {
                let active = settings.skin == skin;
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new(skin.label_es())
                                .size(12.5_f32)
                                .color(if active { ACTIVE_FG } else { TEXT_PRIMARY }),
                        )
                        .fill(if active { ACTIVE_BG } else { BG_ELEVATED })
                        .stroke(Stroke::NONE)
                        .corner_radius(CornerRadius::same(8)),
                    )
                    .clicked()
                {
                    settings.skin = skin;
                    settings.save();
                }
            }
        });
    });

    ui.add_space(12.0_f32);

    if let Some(id) = &snap.identity {
        card_frame().show(ui, |ui| {
            ui.label(
                RichText::new("Información del hardware")
                    .size(13.5_f32)
                    .strong()
                    .color(TEXT_PRIMARY),
            );
            ui.add_space(6.0_f32);
            kv_row(ui, "Modelo", &id.name);
            kv_row(ui, "Conexión", id.connection.label_es());
            kv_row(ui, "VID / PID", &format!("{:04X}:{:04X}", id.vid, id.pid));
            kv_row(ui, "CID / MID", &format!("{} / {}", id.cid, id.mid));
            kv_row(ui, "Firmware ratón", &snap.config.mouse_firmware);
            kv_row(ui, "Firmware receptor", &snap.config.dongle_firmware);
        });
    }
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
            ui.label(RichText::new(subtitle).size(11.5_f32).color(TEXT_SECONDARY));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            toggle_switch(ui, value);
        });
    });
}

fn kv_row(ui: &mut egui::Ui, key: &str, val: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(key).size(12.0_f32).color(TEXT_SECONDARY));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(val)
                    .size(12.0_f32)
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
