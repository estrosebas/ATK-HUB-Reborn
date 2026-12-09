use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Stroke, Style, Visuals};

// Matte dark fallback when wallpaper = "default"
pub const BG_CANVAS: Color32 = Color32::from_rgb(10, 13, 22);

// Deep translucent navy-tinted glass matching original ATK HUB over dark wallpapers
pub const GLASS_NAV: Color32 = Color32::from_rgba_premultiplied(5, 8, 18, 128);
pub const GLASS_SIDEBAR: Color32 = Color32::from_rgba_premultiplied(5, 8, 20, 152);
pub const GLASS_SURFACE: Color32 = Color32::from_rgba_premultiplied(10, 14, 28, 168);
pub const GLASS_PILL: Color32 = Color32::from_rgba_premultiplied(20, 22, 28, 26);
pub const GLASS_PILL_ACTIVE: Color32 = Color32::from_rgba_premultiplied(34, 38, 48, 42);
pub const GLASS_ELEVATED: Color32 = Color32::from_rgba_premultiplied(24, 28, 40, 218);

pub const HAIRLINE: Color32 = Color32::from_rgba_premultiplied(18, 20, 26, 20);
pub const HAIRLINE_HOVER: Color32 = Color32::from_rgba_premultiplied(64, 68, 82, 64);

// Crisp white active control fill
pub const ACTIVE_BG: Color32 = Color32::from_rgb(243, 244, 246);
pub const ACTIVE_FG: Color32 = Color32::from_rgb(15, 17, 22);

// ATK signature orange — strictly for logo bolt & mouse button dashed rings
pub const ATK_ORANGE: Color32 = Color32::from_rgb(249, 115, 22);

pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(240, 243, 248);
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(168, 176, 192);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(112, 122, 140);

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
    visuals.window_fill = Color32::from_rgba_unmultiplied(12, 16, 28, 244);
    visuals.window_stroke = Stroke::new(1.0_f32, HAIRLINE);
    visuals.extreme_bg_color = Color32::from_rgba_unmultiplied(10, 14, 24, 200);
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

pub fn flat_section() -> egui::Frame {
    egui::Frame::new()
        .fill(GLASS_SURFACE)
        .stroke(Stroke::new(1.0_f32, HAIRLINE))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(16))
}
