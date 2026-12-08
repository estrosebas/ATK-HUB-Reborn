use crate::theme::{ACCENT_ORANGE, STATUS_ERR, STATUS_OK, STATUS_WARN, TEXT_SECONDARY};
use atk_protocol::MouseSkin;
use egui::{Color32, CornerRadius, Painter, Pos2, Rect, Stroke, Vec2, pos2, vec2};

/// Draw the ATK lightning bolt brand emblem.
pub fn draw_atk_logo(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let s = size * 0.5;
    let pts = vec![
        pos2(center.x + s * 0.12, center.y - s * 0.95),
        pos2(center.x - s * 0.72, center.y + s * 0.12),
        pos2(center.x - s * 0.05, center.y + s * 0.12),
        pos2(center.x - s * 0.20, center.y + s * 0.95),
        pos2(center.x + s * 0.72, center.y - s * 0.15),
        pos2(center.x + s * 0.06, center.y - s * 0.15),
    ];
    painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
}

/// Draw a crisp 2.4G wireless signal icon.
pub fn draw_wireless_icon(painter: &Painter, center: Pos2, size: f32, color: Color32) {
    let r1 = size * 0.22;
    let r2 = size * 0.44;
    let base = pos2(center.x, center.y + size * 0.25);
    painter.circle_filled(base, size * 0.09, color);

    for radius in [r1, r2] {
        let mut pts = Vec::with_capacity(12);
        for i in 0..=10 {
            let t = i as f32 / 10.0;
            let angle = std::f32::consts::PI * (1.22 + t * 0.56);
            pts.push(pos2(
                base.x + radius * angle.cos(),
                base.y + radius * angle.sin(),
            ));
        }
        painter.add(egui::Shape::line(pts, Stroke::new(1.5, color)));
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
    let body = Rect::from_min_size(top_left, vec2(22.0, 11.0));
    let tip = Rect::from_min_size(pos2(body.right() + 1.0, body.top() + 3.0), vec2(2.5, 5.0));

    let border_col = if online { TEXT_SECONDARY } else { Color32::from_gray(90) };
    painter.rect_stroke(body, CornerRadius::same(2), Stroke::new(1.2, border_col), egui::StrokeKind::Inside);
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
        let frac = (percent as f32 / 100.0).clamp(0.05, 1.0);
        let inner = body.shrink(2.2);
        let fill_rect = Rect::from_min_size(inner.min, vec2(inner.width() * frac, inner.height()));
        painter.rect_filled(fill_rect, CornerRadius::same(1), fill_col);
    }
}

/// Draw a clean, high-craft procedural top-down ATK A9 Plus NK mouse silhouette.
/// Supports White, Black, and RoseRed finishes with zero external asset bloat.
pub fn draw_a9_mouse(painter: &Painter, center: Pos2, height: f32, skin: MouseSkin) {
    let w = height * 0.54;
    let h = height;

    let (body_fill, body_hi, seam_col, wheel_col, logo_col, side_btn_col) = match skin {
        MouseSkin::White => (
            Color32::from_rgb(236, 238, 242),
            Color32::from_rgb(248, 249, 252),
            Color32::from_rgb(176, 181, 190),
            Color32::from_rgb(36, 39, 46),
            Color32::from_rgb(206, 210, 218),
            Color32::from_rgb(44, 47, 56),
        ),
        MouseSkin::Black => (
            Color32::from_rgb(32, 34, 40),
            Color32::from_rgb(46, 49, 57),
            Color32::from_rgb(18, 19, 24),
            Color32::from_rgb(20, 22, 26),
            Color32::from_rgb(16, 17, 21),
            Color32::from_rgb(56, 60, 70),
        ),
        MouseSkin::RoseRed => (
            Color32::from_rgb(204, 34, 68),
            Color32::from_rgb(224, 52, 86),
            Color32::from_rgb(138, 18, 44),
            Color32::from_rgb(30, 32, 38),
            Color32::from_rgb(164, 22, 52),
            Color32::from_rgb(42, 44, 52),
        ),
    };

    // Soft ambient shadow behind mouse
    let shadow_rect = Rect::from_center_size(
        pos2(center.x, center.y + h * 0.03),
        Vec2::new(w * 1.06, h * 1.03),
    );
    painter.rect_filled(
        shadow_rect,
        CornerRadius::same((w * 0.46) as u8),
        Color32::from_rgba_unmultiplied(0, 0, 0, 85),
    );

    // Side thumb buttons (left edge)
    let btn1 = Rect::from_min_size(
        pos2(center.x - w * 0.515, center.y - h * 0.14),
        vec2(w * 0.06, h * 0.115),
    );
    let btn2 = Rect::from_min_size(
        pos2(center.x - w * 0.515, center.y - h * 0.005),
        vec2(w * 0.06, h * 0.115),
    );
    painter.rect_filled(btn1, CornerRadius::same(3), side_btn_col);
    painter.rect_filled(btn2, CornerRadius::same(3), side_btn_col);

    // Main ergonomic shell
    let shell = Rect::from_center_size(center, vec2(w, h));
    let shell_radius = CornerRadius {
        nw: (w * 0.44) as u8,
        ne: (w * 0.44) as u8,
        sw: (w * 0.48) as u8,
        se: (w * 0.48) as u8,
    };
    painter.rect_filled(shell, shell_radius, body_fill);

    // Subtle top crown sheen
    let sheen = Rect::from_center_size(
        pos2(center.x, center.y - h * 0.18),
        vec2(w * 0.84, h * 0.50),
    );
    painter.rect_filled(
        sheen,
        CornerRadius::same((w * 0.36) as u8),
        Color32::from_rgba_unmultiplied(body_hi.r(), body_hi.g(), body_hi.b(), 110),
    );

    // Subtle outer rim stroke
    painter.rect_stroke(
        shell,
        shell_radius,
        Stroke::new(1.2, Color32::from_rgba_unmultiplied(255, 255, 255, 24)),
        egui::StrokeKind::Inside,
    );

    // Horizontal button split seam (separates L/R paddles from palm shell)
    let seam_y = center.y - h * 0.08;
    painter.line_segment(
        [
            pos2(shell.left() + w * 0.03, seam_y),
            pos2(shell.right() - w * 0.03, seam_y),
        ],
        Stroke::new(1.2, seam_col),
    );

    // Vertical center split between Left and Right click paddles
    painter.line_segment(
        [pos2(center.x, shell.top() + 2.0), pos2(center.x, seam_y)],
        Stroke::new(1.4, seam_col),
    );

    // Scroll wheel recess + wheel cylinder
    let wheel_well = Rect::from_center_size(
        pos2(center.x, center.y - h * 0.285),
        vec2(w * 0.175, h * 0.205),
    );
    painter.rect_filled(wheel_well, CornerRadius::same((w * 0.085) as u8), seam_col);

    let wheel = wheel_well.shrink(2.0);
    painter.rect_filled(wheel, CornerRadius::same((w * 0.07) as u8), wheel_col);

    // Scroll wheel grip grooves
    for i in 0..5 {
        let gy = wheel.top() + wheel.height() * (0.18 + i as f32 * 0.16);
        painter.line_segment(
            [pos2(wheel.left() + 2.0, gy), pos2(wheel.right() - 2.0, gy)],
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 38)),
        );
    }

    // Small DPI/battery status LED slit above wheel
    let led = Rect::from_center_size(
        pos2(center.x, center.y - h * 0.425),
        vec2(w * 0.07, h * 0.015),
    );
    painter.rect_filled(led, CornerRadius::same(1), ACCENT_ORANGE);

    // Subtle ATK lightning emblem on palm rest
    draw_atk_logo(
        painter,
        pos2(center.x, center.y + h * 0.25),
        w * 0.24,
        logo_col,
    );
}
