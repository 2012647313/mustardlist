use eframe::egui::{self, Color32, FontFamily, FontId, Stroke, TextStyle};

pub const INK: Color32 = Color32::from_rgb(56, 59, 61);
pub const MUTED: Color32 = Color32::from_rgb(123, 130, 134);
pub const FAINT: Color32 = Color32::from_rgb(181, 188, 190);
pub const BLUE: Color32 = Color32::from_rgb(45, 126, 169);
pub const DUE_BLUE: Color32 = Color32::from_rgb(31, 105, 153);
pub const SIDEBAR: Color32 = Color32::from_rgb(244, 246, 246);
pub const PAPER: Color32 = Color32::from_rgb(250, 250, 249);
pub const SELECTED_BLUE: Color32 = Color32::from_rgb(44, 139, 187);
pub const STAR_RED: Color32 = Color32::from_rgb(204, 39, 36);
pub const QUICK_BAR: Color32 = Color32::from_rgba_premultiplied(35, 35, 33, 188);

pub fn configure(context: &egui::Context) {
    context.set_theme(egui::Theme::Light);
    context.style_mut_of(egui::Theme::Light, |style| {
        style.spacing.item_spacing = egui::vec2(6.0, 5.0);
        style.spacing.button_padding = egui::vec2(7.0, 4.0);
        style.spacing.interact_size.y = 28.0;
        style.visuals.dark_mode = false;
        style.visuals.panel_fill = Color32::TRANSPARENT;
        style.visuals.window_fill = PAPER;
        style.visuals.extreme_bg_color = Color32::from_rgb(246, 246, 244);
        style.visuals.faint_bg_color = Color32::from_rgb(239, 241, 241);
        style.visuals.selection.bg_fill = Color32::from_rgb(111, 178, 212);
        style.visuals.selection.stroke = Stroke::new(1.0, Color32::WHITE);
        style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, INK);
        style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, INK);
        style.visuals.widgets.active.fg_stroke = Stroke::new(1.0, INK);

        style
            .text_styles
            .insert(TextStyle::Body, FontId::new(13.0, FontFamily::Proportional));
        style.text_styles.insert(
            TextStyle::Button,
            FontId::new(13.0, FontFamily::Proportional),
        );
        style.text_styles.insert(
            TextStyle::Heading,
            FontId::new(18.0, FontFamily::Proportional),
        );
        style.text_styles.insert(
            TextStyle::Small,
            FontId::new(11.0, FontFamily::Proportional),
        );
    });
}
