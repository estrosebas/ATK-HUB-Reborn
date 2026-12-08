use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Stroke, Style, Visuals};

// Matte dark fallback when wallpaper = "default"
pub const BG_CANVAS: Color32 = Color32::from_rgb(13, 14, 17); // #0D0E11

// Translucent glass layers (premultiplied RGBA) that let full-bleed wallpapers shine through
pub const GLASS_NAV: Color32 = Color32::from_rgba_premultiplied(6, 8, 14, 150);
pub const GLASS_SIDEBAR: Color32 = Color32::from_rgba_premultiplied(7, 9, 17, 178);
pub const GLASS_SURFACE: Color32 = Color32::from_rgba_premultiplied(12, 15, 24, 182);
pub const GLASS_PILL: Color32 = Color32::from_rgba_premultiplied(22, 22, 22, 22);
pub const GLASS_PILL_ACTIVE: Color32 = Color32::from_rgba_premultiplied(34, 34, 34, 34);
pub const GLASS_ELEVATED: Color32 = Color32::from_rgba_premultiplied(29, 32, 42, 210);

pub const HAIRLINE: Color32 = Color32::from_rgba_premultiplied(22, 22, 22, 22);
pub const HAIRLINE_HOVER: Color32 = Color32::from_rgba_premultiplied(64, 64, 64, 64);

// Crisp white active control fill
pub const ACTIVE_BG: Color32 = Color32::from_rgb(243, 244, 246);
pub const ACTIVE_FG: Color32 = Color32::from_rgb(17, 18, 21);

// ATK signature orange — strictly for logo bolt & mouse button dashed rings
pub const ATK_ORANGE: Color32 = Color32::from_rgb(249, 115, 22);

pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(241, 244, 249);
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(172, 180, 194);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(120, 128, 144);

pub const STATUS_OK: Color32 = Color32::from_rgb(34, 197, 94);
pub const STATUS_WARN: Color32 = Color32::from_rgb(245, 158, 11);
pub const STATUS_ERR: Color32 = Color32::from_rgb(239, 68, 68);

pub fn install_theme(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    if let Ok(bytes) = std::fs::read(r"C:\Windows\Fonts\segoeui.ttf") {
        fonts
            .font_data
            .insert("segoe_ui".to_owned(), FontData::from_owned(bytes).into());
        if let Some(prop) = fonts.families.get_mut(&FontFamily::Proportional) {
            prop.insert(0, "segoe_ui".to_owned());
        }
    }
    ctx.set_fonts(fonts);

    let mut visuals = Visuals::dark();
    visuals.panel_fill = Color32::TRANSPARENT;
    visuals.window_fill = Color32::from_rgba_unmultiplied(16, 20, 32, 242);
    visuals.window_stroke = Stroke::new(1.0_f32, HAIRLINE);
    visuals.extreme_bg_color = Color32::from_rgba_unmultiplied(12, 15, 24, 200);
    visuals.faint_bg_color = GLASS_PILL;
    visuals.selection.bg_fill = ACTIVE_BG;
    visuals.selection.stroke = Stroke::new(1.0_f32, ACTIVE_FG);

    visuals.widgets.noninteractive.bg_fill = Color32::TRANSPARENT;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, HAIRLINE);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(8);

    visuals.widgets.inactive.bg_fill = GLASS_PILL;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    visuals.widgets.inactive.corner_radius = CornerRadius::same(8);

    visuals.widgets.hovered.bg_fill = GLASS_PILL_ACTIVE;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    visuals.widgets.hovered.corner_radius = CornerRadius::same(8);

    visuals.widgets.active.bg_fill = ACTIVE_BG;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, ACTIVE_FG);
    visuals.widgets.active.bg_stroke = Stroke::NONE;
    visuals.widgets.active.corner_radius = CornerRadius::same(8);

    let mut style = Style::default();
    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(10.0_f32, 10.0_f32);
    style.spacing.button_padding = egui::vec2(12.0_f32, 7.0_f32);
    ctx.set_style(style);
}

/// Understated ATK-style toggle switch.
pub fn toggle_switch(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    let desired_size = egui::vec2(40.0_f32, 22.0_f32);
    let (rect, mut response) = ui.allocate_exact_size(desired_size, egui::Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    if ui.is_rect_visible(rect) {
        let how_on = ui.ctx().animate_bool_responsive(response.id, *on);
        let radius = rect.height() * 0.5_f32;
        let bg = if *on {
            Color32::from_rgb(236, 238, 242)
        } else {
            Color32::from_rgba_unmultiplied(255, 255, 255, 36)
        };
        let knob = if *on {
            Color32::from_rgb(17, 18, 21)
        } else {
            Color32::from_rgb(200, 206, 216)
        };
        ui.painter().rect_filled(rect, radius, bg);
        let circle_x = egui::lerp((rect.left() + radius)..=(rect.right() - radius), how_on);
        let center = egui::pos2(circle_x, rect.center().y);
        ui.painter().circle_filled(center, radius - 3.0_f32, knob);
    }
    response
}

/// Subtle translucent flat section (no heavy opaque box border).
pub fn flat_section() -> egui::Frame {
    egui::Frame::new()
        .fill(GLASS_SURFACE)
        .stroke(Stroke::new(1.0_f32, HAIRLINE))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(16))
}
