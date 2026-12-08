use crate::asset_cache::MouseTextureCache;
use crate::mouse_art::{draw_battery_icon, draw_mouse_visual, draw_wireless_icon};
use crate::theme::{
    ACTIVE_BG, BG_ELEVATED, BG_SURFACE, BORDER_HOVER, BORDER_SUBTLE, TEXT_MUTED, TEXT_PRIMARY,
    TEXT_SECONDARY,
};
use atk_core::{AppSettings, ConnectionState, DeviceCommand, DeviceSnapshot, DeviceWorker};
use atk_protocol::MouseSkin;
use egui::{Align2, Color32, CornerRadius, FontId, RichText, Sense, Stroke, pos2, vec2};

pub fn show_home(
    ui: &mut egui::Ui,
    snap: &DeviceSnapshot,
    settings: &mut AppSettings,
    worker: &DeviceWorker,
    textures: &mut MouseTextureCache,
) -> bool {
    let mut open_device = false;
    let avail = ui.available_rect_before_wrap();

    let center_y = avail.center().y - 16.0_f32;
    let card_size = vec2(336.0_f32, 404.0_f32);
    let card_rect = egui::Rect::from_center_size(pos2(avail.center().x, center_y), card_size);

    match (&snap.identity, &snap.state) {
        (Some(id), _) => {
            let tex_id = textures.get_or_load(ui.ctx(), settings.skin).cloned();
            let resp = ui.allocate_rect(card_rect, Sense::click());
            let hovered = resp.hovered();
            let border_col = if hovered { BORDER_HOVER } else { BORDER_SUBTLE };

            let p = ui.painter();
            p.rect(
                card_rect,
                CornerRadius::same(16),
                BG_SURFACE,
                Stroke::new(1.0_f32, border_col),
                egui::StrokeKind::Inside,
            );

            // Upper showcase with the real ATK mouse render
            let preview_h = 278.0_f32;
            let divider_y = card_rect.top() + preview_h;
            draw_mouse_visual(
                p,
                pos2(card_rect.center().x, card_rect.top() + preview_h * 0.50_f32),
                206.0_f32,
                settings.skin,
                tex_id.as_ref(),
            );

            // Subtle horizontal divider (exact ATK HUB card structure)
            p.line_segment(
                [
                    pos2(card_rect.left() + 1.0_f32, divider_y),
                    pos2(card_rect.right() - 1.0_f32, divider_y),
                ],
                Stroke::new(1.0_f32, BORDER_SUBTLE),
            );

            // Bottom metadata zone
            let left_x = card_rect.left() + 24.0_f32;
            p.text(
                pos2(left_x, divider_y + 28.0_f32),
                Align2::LEFT_TOP,
                &id.name,
                FontId::proportional(21.0_f32),
                TEXT_PRIMARY,
            );

            // Wireless icon | Battery bar + %
            let row_y = divider_y + 72.0_f32;
            draw_wireless_icon(p, pos2(left_x + 7.0_f32, row_y + 5.0_f32), 15.0_f32, TEXT_SECONDARY);

            p.line_segment(
                [pos2(left_x + 23.0_f32, row_y), pos2(left_x + 23.0_f32, row_y + 11.0_f32)],
                Stroke::new(1.0_f32, BORDER_SUBTLE),
            );

            draw_battery_icon(
                p,
                pos2(left_x + 33.0_f32, row_y),
                snap.battery.percent,
                snap.battery.charging,
                snap.battery.online,
            );

            let bat_text = if !snap.battery.online {
                "En suspensión".to_string()
            } else if snap.battery.charging {
                format!("{}% · Cargando", snap.battery.percent)
            } else {
                format!("{}%", snap.battery.percent)
            };
            p.text(
                pos2(left_x + 63.0_f32, row_y + 5.5_f32),
                Align2::LEFT_CENTER,
                bat_text,
                FontId::proportional(13.0_f32),
                TEXT_SECONDARY,
            );

            // Right-side skin color swatches (White / Black / RoseRed)
            let mut swatch_clicked = false;
            let swatch_base_x = card_rect.right() - 26.0_f32;
            for (i, skin) in MouseSkin::ALL.iter().rev().enumerate() {
                let cx = swatch_base_x - (i as f32) * 22.0_f32;
                let cy = row_y + 5.5_f32;
                let srect = egui::Rect::from_center_size(pos2(cx, cy), vec2(16.0_f32, 16.0_f32));
                let sresp = ui.interact(srect, ui.id().with(("home_skin", i)), Sense::click());
                let rgb = skin.swatch_rgb();
                let col = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                let active = settings.skin == *skin;
                p.circle_filled(pos2(cx, cy), 6.0_f32, col);
                p.circle_stroke(
                    pos2(cx, cy),
                    7.5_f32,
                    Stroke::new(
                        if active { 1.6_f32 } else { 1.0_f32 },
                        if active { ACTIVE_BG } else { BORDER_SUBTLE },
                    ),
                );
                if sresp.clicked() {
                    settings.skin = *skin;
                    settings.save();
                    swatch_clicked = true;
                }
                sresp.on_hover_text(format!("Color: {}", skin.label_es()));
            }

            if hovered {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }

            if resp.clicked() && !swatch_clicked {
                open_device = true;
            }
        }
        (None, state) => {
            let tex_id = textures.get_or_load(ui.ctx(), MouseSkin::Black).cloned();
            let p = ui.painter();
            p.rect(
                card_rect,
                CornerRadius::same(16),
                BG_SURFACE,
                Stroke::new(1.0_f32, BORDER_SUBTLE),
                egui::StrokeKind::Inside,
            );

            draw_mouse_visual(
                p,
                pos2(card_rect.center().x, card_rect.top() + 136.0_f32),
                164.0_f32,
                MouseSkin::Black,
                tex_id.as_ref(),
            );

            let title = if *state == ConnectionState::Searching {
                "Buscando dispositivos ATK…"
            } else {
                "Ningún dispositivo conectado"
            };
            p.text(
                pos2(card_rect.center().x, card_rect.top() + 260.0_f32),
                Align2::CENTER_CENTER,
                title,
                FontId::proportional(16.0_f32),
                TEXT_PRIMARY,
            );
            p.text(
                pos2(card_rect.center().x, card_rect.top() + 286.0_f32),
                Align2::CENTER_CENTER,
                "Conecta el receptor 2.4G o el cable USB",
                FontId::proportional(13.0_f32),
                TEXT_SECONDARY,
            );

            let btn_rect = egui::Rect::from_center_size(
                pos2(card_rect.center().x, card_rect.top() + 344.0_f32),
                vec2(160.0_f32, 36.0_f32),
            );
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(btn_rect), |ui| {
                if ui
                    .add_sized(
                        btn_rect.size(),
                        egui::Button::new(RichText::new("Reescanear").color(TEXT_PRIMARY))
                            .fill(BG_ELEVATED)
                            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE)),
                    )
                    .clicked()
                {
                    worker.send(DeviceCommand::RefreshNow);
                }
            });
        }
    }

    // Bottom informational footer matching ATK HUB
    ui.painter().text(
        pos2(avail.center().x, avail.bottom() - 22.0_f32),
        Align2::CENTER_CENTER,
        "El controlador no reconoce la conexión por Bluetooth. Utiliza el receptor 2.4G o una conexión por cable",
        FontId::proportional(12.5_f32),
        TEXT_MUTED,
    );

    open_device
}
