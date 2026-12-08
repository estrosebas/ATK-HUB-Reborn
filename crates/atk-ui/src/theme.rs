use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Stroke, Style, Visuals};

// Neutral matte ATK HUB dark palette (no AI glow/neon tint)
pub const BG_CANVAS: Color32 = Color32::from_rgb(13, 14, 17); // #0D0E11
pub const BG_SIDEBAR: Color32 = Color32::from_rgb(19, 20, 23); // #131417
pub const BG_SURFACE: Color32 = Color32::from_rgb(24, 25, 29); // #18191D
pub const BG_ELEVATED: Color32 = Color32::from_rgb(34, 36, 41); // #222429
pub const BG_HOVER: Color32 = Color32::from_rgb(44, 47, 54); // #2C2F36
pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(42, 44, 50); // #2A2C32
pub const BORDER_HOVER: Color32 = Color32::from_rgb(92, 96, 108); // #5C606C

// Crisp white active control fill (real ATK HUB style)
pub const ACTIVE_BG: Color32 = Color32::from_rgb(243, 244, 246);
pub const ACTIVE_FG: Color32 = Color32::from_rgb(17, 18, 21);

// ATK signature orange — reserved strictly for the logo bolt & mouse button rings
pub const ATK_ORANGE: Color32 = Color32::from_rgb(249, 115, 22);

pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(243, 244, 246);
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(156, 163, 175);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(107, 114, 128);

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
    visuals.panel_fill = BG_CANVAS;
    visuals.window_fill = BG_SURFACE;
    visuals.extreme_bg_color = Color32::from_rgb(10, 11, 13);
    visuals.faint_bg_color = BG_ELEVATED;
    visuals.selection.bg_fill = ACTIVE_BG;
    visuals.selection.stroke = Stroke::new(1.0_f32, ACTIVE_FG);

    visuals.widgets.noninteractive.bg_fill = BG_SURFACE;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(8);

    visuals.widgets.inactive.bg_fill = BG_ELEVATED;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(8);

    visuals.widgets.hovered.bg_fill = BG_HOVER;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, Color32::WHITE);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, BORDER_HOVER);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(8);

    visuals.widgets.active.bg_fill = ACTIVE_BG;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, ACTIVE_FG);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACTIVE_BG);
    visuals.widgets.active.corner_radius = CornerRadius::same(8);

    let mut style = Style::default();
    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(10.0_f32, 10.0_f32);
    style.spacing.button_padding = egui::vec2(12.0_f32, 7.0_f32);
    ctx.set_style(style);
}

/// Understated ATK-style toggle switch (neutral white when on, matte grey when off).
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
            Color32::from_rgb(48, 51, 59)
        };
        let knob = if *on {
            Color32::from_rgb(17, 18, 21)
        } else {
            Color32::from_rgb(185, 190, 200)
        };
        ui.painter().rect_filled(rect, radius, bg);
        let circle_x = egui::lerp((rect.left() + radius)..=(rect.right() - radius), how_on);
        let center = egui::pos2(circle_x, rect.center().y);
        ui.painter().circle_filled(center, radius - 3.0_f32, knob);
    }
    response
}

/// Clean flat card matching ATK HUB right-panel sections.
pub fn card_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(BG_SURFACE)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::same(16))
}
