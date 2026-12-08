use crate::theme::{ATK_ORANGE, STATUS_ERR, STATUS_OK, STATUS_WARN, TEXT_PRIMARY, TEXT_SECONDARY};
use atk_protocol::MouseSkin;
use egui::{Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Stroke, TextureHandle, Vec2, pos2, vec2};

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
        painter.add(egui::Shape::line(pts, Stroke::new(1.4_f32, color)));
    }
}

/// Draw a crisp horizontal battery gauge with dynamic fill color.
pub fn draw_battery_icon(
    painter: &Painter,
    top_left: Pos2,
    percent: u8,
    charging: bool,
    online: bool,
) {
    let body = Rect::from_min_size(top_left, vec2(22.0_f32, 11.0_f32));
    let tip = Rect::from_min_size(
        pos2(body.right() + 1.0_f32, body.top() + 3.0_f32),
        vec2(2.5_f32, 5.0_f32),
    );

    let border_col = if online {
        TEXT_SECONDARY
    } else {
        Color32::from_gray(90)
    };
    painter.rect_stroke(
        body,
        CornerRadius::same(2),
        Stroke::new(1.2_f32, border_col),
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
            Color32::from_rgb(220, 224, 232)
        };
        let frac = (percent as f32 / 100.0_f32).clamp(0.05_f32, 1.0_f32);
        let inner = body.shrink(2.2_f32);
        let fill_rect = Rect::from_min_size(inner.min, vec2(inner.width() * frac, inner.height()));
        painter.rect_filled(fill_rect, CornerRadius::same(1), fill_col);
    }
}

/// Draw the real ATK mouse product render (.webp texture) if loaded,
/// falling back cleanly to a minimal silhouette while decoding.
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
        let pt = pos2(center.x + radius * angle.cos(), center.y + radius * angle.sin());
        painter.circle_filled(pt, 1.5_f32, color);
    }
}

/// Draw the exact ATK HUB translucent floating dark button callout card
/// (two lines: muted grey label on top, crisp white active binding below).
pub fn draw_atk_callout_pill(
    painter: &Painter,
    anchor: Pos2,
    align_left: bool,
    top_label: &str,
    bottom_value: &str,
) {
    let w = 132.0_f32;
    let h = 46.0_f32;
    let rect = if align_left {
        Rect::from_min_size(pos2(anchor.x, anchor.y - h * 0.5_f32), vec2(w, h))
    } else {
        Rect::from_min_size(pos2(anchor.x - w, anchor.y - h * 0.5_f32), vec2(w, h))
    };

    // Subtle soft drop shadow
    painter.rect_filled(
        rect.translate(vec2(0.0_f32, 3.0_f32)),
        CornerRadius::same(8),
        Color32::from_rgba_unmultiplied(0, 0, 0, 95),
    );
    // Translucent matte dark pill (exact ATK HUB look, no neon border)
    painter.rect_filled(
        rect,
        CornerRadius::same(8),
        Color32::from_rgba_unmultiplied(44, 46, 52, 236),
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 16)),
        egui::StrokeKind::Inside,
    );

    let (tx, align) = if align_left {
        (rect.left() + 12.0_f32, Align2::LEFT_TOP)
    } else {
        (rect.right() - 12.0_f32, Align2::RIGHT_TOP)
    };
    painter.text(
        pos2(tx, rect.top() + 7.0_f32),
        align,
        top_label,
        FontId::proportional(11.0_f32),
        TEXT_SECONDARY,
    );
    painter.text(
        pos2(tx, rect.top() + 23.0_f32),
        align,
        bottom_value,
        FontId::proportional(13.0_f32),
        TEXT_PRIMARY,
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
