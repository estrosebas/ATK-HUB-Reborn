use crate::mouse_art::{draw_a9_mouse, draw_battery_icon, draw_wireless_icon};
use crate::theme::{
    ACCENT_ORANGE, BG_ELEVATED, BG_SURFACE, BORDER_SUBTLE, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use atk_core::{AppSettings, ConnectionState, DeviceCommand, DeviceSnapshot, DeviceWorker};
use atk_protocol::MouseSkin;
use egui::{Align2, Color32, CornerRadius, FontId, RichText, Sense, Stroke, pos2, vec2};

pub fn show_home(
    ui: &mut egui::Ui,
    snap: &DeviceSnapshot,
    settings: &mut AppSettings,
    worker: &DeviceWorker,
) -> bool {
    let mut open_device = false;
    let avail = ui.available_rect_before_wrap();

    // Main centered card area
    let center_y = avail.center().y - 16.0;
    let card_size = vec2(328.0, 390.0);
    let card_rect = egui::Rect::from_center_size(pos2(avail.center().x, center_y), card_size);

    match (&snap.identity, &snap.state) {
        (Some(id), _) => {
            let resp = ui.allocate_rect(card_rect, Sense::click());
            let hovered = resp.hovered();
            let border_col = if hovered {
                Color32::from_rgb(130, 136, 154)
            } else {
                BORDER_SUBTLE
            };

            let p = ui.painter();
            p.rect(
                card_rect,
                CornerRadius::same(16),
                BG_SURFACE,
                Stroke::new(1.2, border_col),
                egui::StrokeKind::Inside,
            );

            // Top mouse showcase area
            let preview_h = 268.0;
            let divider_y = card_rect.top() + preview_h;
            draw_a9_mouse(
                p,
                pos2(card_rect.center().x, card_rect.top() + preview_h * 0.50),
                182.0,
                settings.skin,
            );

            // Hairline divider matching ATK HUB card
            p.line_segment(
                [
                    pos2(card_rect.left() + 1.0, divider_y),
                    pos2(card_rect.right() - 1.0, divider_y),
                ],
                Stroke::new(1.0, BORDER_SUBTLE),
            );

            // Bottom metadata zone
            let left_x = card_rect.left() + 22.0;
            p.text(
                pos2(left_x, divider_y + 26.0),
                Align2::LEFT_TOP,
                &id.name,
                FontId::proportional(21.0),
                TEXT_PRIMARY,
            );

            // Wireless icon + Battery bar + percentage
            let row_y = divider_y + 68.0;
            draw_wireless_icon(p, pos2(left_x + 7.0, row_y + 5.0), 15.0, TEXT_SECONDARY);

            // Vertical separator
            p.line_segment(
                [pos2(left_x + 22.0, row_y), pos2(left_x + 22.0, row_y + 11.0)],
                Stroke::new(1.0, BORDER_SUBTLE),
            );

            draw_battery_icon(
                p,
                pos2(left_x + 32.0, row_y),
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
                pos2(left_x + 62.0, row_y + 5.5),
                Align2::LEFT_CENTER,
                bat_text,
                FontId::proportional(13.0),
                TEXT_SECONDARY,
            );

            // Right-side skin color swatches (White / Black / RoseRed)
            let mut swatch_clicked = false;
            let swatch_base_x = card_rect.right() - 24.0;
            for (i, skin) in MouseSkin::ALL.iter().rev().enumerate() {
                let cx = swatch_base_x - (i as f32) * 22.0;
                let cy = row_y + 5.5;
                let srect = egui::Rect::from_center_size(pos2(cx, cy), vec2(16.0, 16.0));
                let sresp = ui.interact(srect, ui.id().with(("home_skin", i)), Sense::click());
                let rgb = skin.swatch_rgb();
                let col = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                let active = settings.skin == *skin;
                p.circle_filled(pos2(cx, cy), 6.5, col);
                p.circle_stroke(
                    pos2(cx, cy),
                    7.5,
                    Stroke::new(
                        if active { 1.8 } else { 1.0 },
                        if active { ACCENT_ORANGE } else { BORDER_SUBTLE },
                    ),
                );
                if sresp.clicked() {
                    settings.skin = *skin;
                    settings.save();
                    swatch_clicked = true;
                }
                sresp.on_hover_text(format!("Color: {}", skin.label_es()));
            }

            // Subtle hover hint at top-right of card
            if hovered {
                p.text(
                    pos2(card_rect.right() - 16.0, card_rect.top() + 14.0),
                    Align2::RIGHT_TOP,
                    "Configurar →",
                    FontId::proportional(12.0),
                    ACCENT_ORANGE,
                );
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }

            if resp.clicked() && !swatch_clicked {
                open_device = true;
            }
        }
        (None, state) => {
            let p = ui.painter();
            p.rect(
                card_rect,
                CornerRadius::same(16),
                BG_SURFACE,
                Stroke::new(1.0, BORDER_SUBTLE),
                egui::StrokeKind::Inside,
            );

            draw_a9_mouse(
                p,
                pos2(card_rect.center().x, card_rect.top() + 130.0),
                148.0,
                MouseSkin::Black,
            );

            let title = if *state == ConnectionState::Searching {
                "Buscando dispositivos ATK…"
            } else {
                "Ningún dispositivo conectado"
            };
            p.text(
                pos2(card_rect.center().x, card_rect.top() + 245.0),
                Align2::CENTER_CENTER,
                title,
                FontId::proportional(16.0),
                TEXT_PRIMARY,
            );
            p.text(
                pos2(card_rect.center().x, card_rect.top() + 272.0),
                Align2::CENTER_CENTER,
                "Conecta el receptor 2.4G o el cable USB",
                FontId::proportional(13.0),
                TEXT_SECONDARY,
            );

            let btn_rect = egui::Rect::from_center_size(
                pos2(card_rect.center().x, card_rect.top() + 332.0),
                vec2(160.0, 36.0),
            );
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(btn_rect), |ui| {
                if ui
                    .add_sized(
                        btn_rect.size(),
                        egui::Button::new(RichText::new("Reescanear").color(TEXT_PRIMARY))
                            .fill(BG_ELEVATED)
                            .stroke(Stroke::new(1.0, BORDER_SUBTLE)),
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
        pos2(avail.center().x, avail.bottom() - 22.0),
        Align2::CENTER_CENTER,
        "El controlador no reconoce la conexión por Bluetooth. Utiliza el receptor 2.4G o una conexión por cable",
        FontId::proportional(12.5),
        TEXT_MUTED,
    );

    open_device
}
