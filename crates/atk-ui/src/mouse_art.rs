use crate::theme::{ATK_ORANGE, STATUS_ERR, STATUS_OK, STATUS_WARN, TEXT_SECONDARY};
use crate::views::ConfigTab;
use atk_protocol::MouseSkin;
use egui::{
    Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Stroke, TextureHandle, Vec2, pos2,
    vec2,
};

/// Draw the ATK lightning bolt brand emblem.
pub fn draw_atk_logo(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let s = size * 0.5_f32;
    let pts = vec![
        pos2(center.x + s * 0.12_f32, center.y - s * 0.95_f32),
        pos2(center.x - s * 0.72_f32, center.y + s * 0.12_f32),
        pos2(center.x - s * 0.05_f32, center.y + s * 0.12_f32),
        pos2(center.x - s * 0.20_f32, center.y + s * 0.95_f32),
        pos2(center.x + s * 0.72_f32, center.y - s * 0.15_f32),
        pos2(center.x + s * 0.06_f32, center.y - s * 0.15_f32),
    ];
    painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
}

/// Draw a crisp 2.4G wireless signal icon.
pub fn draw_wireless_icon(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let r1 = size * 0.22_f32;
    let r2 = size * 0.44_f32;
    let base = pos2(center.x, center.y + size * 0.25_f32);
    painter.circle_filled(base, size * 0.09_f32, color);

    for radius in [r1, r2] {
        let mut pts = Vec::with_capacity(12);
        for i in 0..=10 {
            let t = i as f32 / 10.0_f32;
            let angle = std::f32::consts::PI * (1.22_f32 + t * 0.56_f32);
            pts.push(pos2(
                base.x + radius * angle.cos(),
                base.y + radius * angle.sin(),
            ));
        }
        painter.add(egui::Shape::line(pts, Stroke::new(1.3_f32, color)));
    }
}

/// Draw a crisp horizontal battery gauge.
pub fn draw_battery_icon(
    painter: &Painter,
    top_left: Pos2,
    percent: u8,
    charging: bool,
    online: bool,
) {
    let body = Rect::from_min_size(top_left, vec2(20.0_f32, 10.0_f32));
    let tip = Rect::from_min_size(
        pos2(body.right() + 1.0_f32, body.top() + 2.5_f32),
        vec2(2.0_f32, 5.0_f32),
    );

    let border_col = if online {
        TEXT_SECONDARY
    } else {
        Color32::from_gray(90)
    };
    painter.rect_stroke(
        body,
        CornerRadius::same(2),
        Stroke::new(1.1_f32, border_col),
        egui::StrokeKind::Inside,
    );
    painter.rect_filled(tip, CornerRadius::same(1), border_col);

    if online {
        let fill_col = if charging {
            STATUS_OK
        } else if percent <= 15 {
            STATUS_ERR
        } else if percent <= 30 {
            STATUS_WARN
        } else {
            Color32::from_rgb(225, 229, 236)
        };
        let frac = (percent as f32 / 100.0_f32).clamp(0.05_f32, 1.0_f32);
        let inner = body.shrink(2.0_f32);
        let fill_rect = Rect::from_min_size(inner.min, vec2(inner.width() * frac, inner.height()));
        painter.rect_filled(fill_rect, CornerRadius::same(1), fill_col);
    }
}

/// Crisp minimalist monochrome vector icons matching ATK HUB's 8 sidebar entries.
pub fn draw_sidebar_icon(painter: &Painter, center: Pos2, tab: ConfigTab, color: Color32) {
    let st = Stroke::new(1.3_f32, color);
    match tab {
        ConfigTab::Buttons => {
            // Minimal mouse outline
            let r = Rect::from_center_size(center, vec2(10.0_f32, 14.0_f32));
            painter.rect_stroke(r, CornerRadius::same(5), st, egui::StrokeKind::Inside);
            painter.line_segment(
                [pos2(center.x, r.top() + 2.5_f32), pos2(center.x, r.top() + 6.0_f32)],
                st,
            );
        }
        ConfigTab::Macros => {
            // Terminal `>_` box
            let r = Rect::from_center_size(center, vec2(13.0_f32, 11.0_f32));
            painter.rect_stroke(r, CornerRadius::same(2), st, egui::StrokeKind::Inside);
            painter.line_segment(
                [pos2(center.x - 3.5_f32, center.y - 2.0_f32), pos2(center.x - 1.0_f32, center.y)],
                st,
            );
            painter.line_segment(
                [pos2(center.x - 1.0_f32, center.y), pos2(center.x - 3.5_f32, center.y + 2.0_f32)],
                st,
            );
            painter.line_segment(
                [pos2(center.x + 0.5_f32, center.y + 2.0_f32), pos2(center.x + 3.5_f32, center.y + 2.0_f32)],
                st,
            );
        }
        ConfigTab::Dpi => {
            // Square with 4 inner dots
            let r = Rect::from_center_size(center, vec2(12.0_f32, 12.0_f32));
            painter.rect_stroke(r, CornerRadius::same(2), st, egui::StrokeKind::Inside);
            for (dx, dy) in [(-2.2_f32, -2.2_f32), (2.2_f32, -2.2_f32), (-2.2_f32, 2.2_f32), (2.2_f32, 2.2_f32)] {
                painter.circle_filled(pos2(center.x + dx, center.y + dy), 1.1_f32, color);
            }
        }
        ConfigTab::Performance => {
            // Speedometer gauge arc + needle
            let mut pts = Vec::with_capacity(11);
            for i in 0..=10 {
                let a = std::f32::consts::PI * (0.9_f32 + (i as f32 / 10.0_f32) * 1.2_f32);
                pts.push(pos2(center.x + 6.0_f32 * a.cos(), center.y + 1.0_f32 + 6.0_f32 * a.sin()));
            }
            painter.add(egui::Shape::line(pts, st));
            painter.line_segment(
                [pos2(center.x, center.y + 2.0_f32), pos2(center.x + 3.5_f32, center.y - 2.5_f32)],
                st,
            );
        }
        ConfigTab::Parameters => {
            // 3 horizontal sliders
            for (i, knob_x) in [(-2.5_f32), 2.5_f32, -1.0_f32].iter().enumerate() {
                let y = center.y - 4.0_f32 + (i as f32) * 4.0_f32;
                painter.line_segment([pos2(center.x - 6.0_f32, y), pos2(center.x + 6.0_f32, y)], st);
                painter.circle_filled(pos2(center.x + *knob_x, y), 1.6_f32, color);
            }
        }
        ConfigTab::Advanced => {
            // Circle with small bolt
            painter.circle_stroke(center, 6.2_f32, st);
            draw_atk_logo(painter, center, 6.5_f32, color);
        }
        ConfigTab::Profiles => {
            // 2x2 grid squares
            for (dx, dy) in [(-3.2_f32, -3.2_f32), (3.2_f32, -3.2_f32), (-3.2_f32, 3.2_f32), (3.2_f32, 3.2_f32)] {
                let r = Rect::from_center_size(pos2(center.x + dx, center.y + dy), vec2(4.6_f32, 4.6_f32));
                painter.rect_stroke(r, CornerRadius::same(1), st, egui::StrokeKind::Inside);
            }
        }
        ConfigTab::Other => {
            // Minimal gear (outer ring + inner ring)
            painter.circle_stroke(center, 5.5_f32, st);
            painter.circle_stroke(center, 2.2_f32, st);
        }
    }
}

/// Crisp monochrome toolbar icons for the top navbar.
pub fn draw_navbar_icon(painter: &Painter, center: Pos2, kind: &str, color: Color32) {
    let st = Stroke::new(1.35_f32, color);
    match kind {
        "home_back" => {
            // Curved return arrow like ATK HUB's `Inicio` icon
            painter.line_segment(
                [pos2(center.x - 4.5_f32, center.y - 1.5_f32), pos2(center.x + 3.5_f32, center.y - 1.5_f32)],
                st,
            );
            painter.line_segment(
                [pos2(center.x - 4.5_f32, center.y - 1.5_f32), pos2(center.x - 1.5_f32, center.y - 4.2_f32)],
                st,
            );
            painter.line_segment(
                [pos2(center.x - 4.5_f32, center.y - 1.5_f32), pos2(center.x - 1.5_f32, center.y + 1.2_f32)],
                st,
            );
            painter.line_segment(
                [pos2(center.x + 3.5_f32, center.y - 1.5_f32), pos2(center.x + 3.5_f32, center.y + 3.5_f32)],
                st,
            );
            painter.line_segment(
                [pos2(center.x - 2.0_f32, center.y + 3.5_f32), pos2(center.x + 3.5_f32, center.y + 3.5_f32)],
                st,
            );
        }
        "wallpaper" => {
            // Frame with mountain/sun icon (theme / wallpaper)
            let r = Rect::from_center_size(center, vec2(14.0_f32, 12.0_f32));
            painter.rect_stroke(r, CornerRadius::same(2), st, egui::StrokeKind::Inside);
            painter.circle_filled(pos2(center.x - 3.0_f32, center.y - 2.0_f32), 1.3_f32, color);
            painter.line_segment(
                [pos2(r.left() + 2.0_f32, r.bottom() - 2.0_f32), pos2(center.x + 1.0_f32, center.y)],
                st,
            );
            painter.line_segment(
                [pos2(center.x + 1.0_f32, center.y), pos2(r.right() - 2.0_f32, r.bottom() - 2.0_f32)],
                st,
            );
        }
        "refresh" => {
            let mut pts = Vec::with_capacity(14);
            for i in 0..=12 {
                let a = -0.5_f32 + (i as f32 / 12.0_f32) * 4.8_f32;
                pts.push(pos2(center.x + 5.5_f32 * a.cos(), center.y + 5.5_f32 * a.sin()));
            }
            painter.add(egui::Shape::line(pts, st));
            painter.circle_filled(pos2(center.x + 4.8_f32, center.y - 2.6_f32), 1.5_f32, color);
        }
        "settings" => {
            painter.circle_stroke(center, 5.8_f32, st);
            painter.circle_stroke(center, 2.2_f32, st);
        }
        _ => {}
    }
}

/// Draw the real ATK mouse product render (.webp texture) if loaded.
pub fn draw_mouse_visual(
    painter: &Painter,
    center: Pos2,
    target_height: f32,
    skin: MouseSkin,
    texture: Option<&TextureHandle>,
) -> Rect {
    if let Some(tex) = texture {
        let sz = tex.size_vec2();
        let aspect = if sz.y > 0.0_f32 { sz.x / sz.y } else { 0.56_f32 };
        let draw_size = vec2(target_height * aspect, target_height);
        let rect = Rect::from_center_size(center, draw_size);
        let uv = Rect::from_min_max(pos2(0.0_f32, 0.0_f32), pos2(1.0_f32, 1.0_f32));
        painter.image(tex.id(), rect, uv, Color32::WHITE);
        return rect;
    }

    draw_a9_fallback_silhouette(painter, center, target_height, skin)
}

/// Draw the exact ATK HUB dashed orange circular button target ring.
pub fn draw_dashed_ring(painter: &Painter, center: Pos2, radius: f32, color: Color32) {
    let dots = 16;
    for i in 0..dots {
        let angle = (i as f32 / dots as f32) * std::f32::consts::TAU;
        let pt = pos2(
            center.x + radius * angle.cos(),
            center.y + radius * angle.sin(),
        );
        painter.circle_filled(pt, 1.45_f32, color);
    }
}

/// Draw the exact ATK HUB translucent floating dark button callout card
/// (compact matte charcoal, subtle top rim, muted grey top label + crisp white binding).
pub fn draw_atk_callout_pill(
    painter: &Painter,
    anchor: Pos2,
    align_left: bool,
    width: f32,
    top_label: &str,
    bottom_value: &str,
) {
    let h = 44.0_f32;
    let rect = if align_left {
        Rect::from_min_size(pos2(anchor.x, anchor.y - h * 0.5_f32), vec2(width, h))
    } else {
        Rect::from_min_size(pos2(anchor.x - width, anchor.y - h * 0.5_f32), vec2(width, h))
    };

    painter.rect_filled(
        rect.translate(vec2(0.0_f32, 3.0_f32)),
        CornerRadius::same(6),
        Color32::from_rgba_unmultiplied(0, 0, 0, 110),
    );
    painter.rect_filled(
        rect,
        CornerRadius::same(6),
        Color32::from_rgba_unmultiplied(54, 56, 62, 232),
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(6),
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 20)),
        egui::StrokeKind::Inside,
    );

    let (tx, align) = if align_left {
        (rect.left() + 11.0_f32, Align2::LEFT_TOP)
    } else {
        (rect.right() - 11.0_f32, Align2::RIGHT_TOP)
    };
    painter.text(
        pos2(tx, rect.top() + 7.0_f32),
        align,
        top_label,
        FontId::proportional(10.5_f32),
        Color32::from_rgb(176, 180, 188),
    );
    painter.text(
        pos2(tx, rect.top() + 22.0_f32),
        align,
        bottom_value,
        FontId::proportional(12.5_f32),
        Color32::from_rgb(245, 246, 248),
    );
}

fn draw_a9_fallback_silhouette(
    painter: &Painter,
    center: Pos2,
    height: f32,
    skin: MouseSkin,
) -> Rect {
    let w = height * 0.54_f32;
    let h = height;
    let (body_fill, seam_col, wheel_col) = match skin {
        MouseSkin::White => (
            Color32::from_rgb(232, 234, 238),
            Color32::from_rgb(176, 181, 190),
            Color32::from_rgb(36, 39, 46),
        ),
        MouseSkin::Black => (
            Color32::from_rgb(32, 34, 40),
            Color32::from_rgb(18, 19, 24),
            Color32::from_rgb(20, 22, 26),
        ),
        MouseSkin::RoseRed => (
            Color32::from_rgb(204, 34, 68),
            Color32::from_rgb(138, 18, 44),
            Color32::from_rgb(30, 32, 38),
        ),
    };

    let shell = Rect::from_center_size(center, Vec2::new(w, h));
    let shell_radius = CornerRadius {
        nw: (w * 0.44_f32) as u8,
        ne: (w * 0.44_f32) as u8,
        sw: (w * 0.48_f32) as u8,
        se: (w * 0.48_f32) as u8,
    };
    painter.rect_filled(shell, shell_radius, body_fill);

    let seam_y = center.y - h * 0.08_f32;
    painter.line_segment(
        [
            pos2(shell.left() + w * 0.03_f32, seam_y),
            pos2(shell.right() - w * 0.03_f32, seam_y),
        ],
        Stroke::new(1.2_f32, seam_col),
    );
    painter.line_segment(
        [pos2(center.x, shell.top() + 2.0_f32), pos2(center.x, seam_y)],
        Stroke::new(1.4_f32, seam_col),
    );
    let wheel = Rect::from_center_size(
        pos2(center.x, center.y - h * 0.285_f32),
        vec2(w * 0.16_f32, h * 0.19_f32),
    );
    painter.rect_filled(wheel, CornerRadius::same((w * 0.07_f32) as u8), wheel_col);
    let led = Rect::from_center_size(
        pos2(center.x, center.y - h * 0.425_f32),
        vec2(w * 0.07_f32, h * 0.015_f32),
    );
    painter.rect_filled(led, CornerRadius::same(1), ATK_ORANGE);
    shell
}
