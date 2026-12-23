use std::path::Path;
use std::sync::Arc;

use eframe::egui::{
    self, Color32, FontData, FontDefinitions, FontFamily, FontId, Stroke, TextStyle,
};

/// 系统中文字体候选列表：每一项为（字体文件路径，字体集合内的序号）。
/// 按顺序尝试，优先使用微软雅黑等界面观感较好的无衬线字体，覆盖 Windows / macOS / Linux。
const CJK_FONT_CANDIDATES: &[(&str, u32)] = &[
    // Windows
    (r"C:\Windows\Fonts\msyh.ttc", 0),
    (r"C:\Windows\Fonts\Deng.ttf", 0),
    (r"C:\Windows\Fonts\simhei.ttf", 0),
    (r"C:\Windows\Fonts\simsun.ttc", 0),
    // macOS
    ("/System/Library/Fonts/PingFang.ttc", 0),
    ("/System/Library/Fonts/STHeiti Medium.ttc", 0),
    // Linux
    ("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc", 0),
    ("/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc", 0),
    ("/usr/share/fonts/truetype/wqy/wqy-microhei.ttc", 0),
    ("/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc", 0),
];

/// 从本机系统字体目录中查找第一个可读取的中文字体文件。
///
/// 返回字体文件字节内容与字体集合序号（用于 `.ttc` 这类包含多个字形的字体文件）；
/// 若所有候选路径都不存在或读取失败，返回 `None`，此时界面保持 egui 默认字体。
fn load_cjk_font() -> Option<(Vec<u8>, u32)> {
    for (path, index) in CJK_FONT_CANDIDATES {
        if !Path::new(path).is_file() {
            continue;
        }
        if let Ok(bytes) = std::fs::read(path) {
            return Some((bytes, *index));
        }
    }
    None
}

/// 在 egui 默认字体基础上追加中文字体作为回退字体。
///
/// 英文与数字仍由 egui 自带的默认字体渲染，保持原有外观；
/// 默认字体缺少的中文字形会依次回退到加载到的中文字体，从而支持中文显示与中文输入法输入。
fn configure_fonts(context: &egui::Context) {
    let Some((bytes, index)) = load_cjk_font() else {
        return;
    };

    let mut fonts = FontDefinitions::default();
    let mut font_data = FontData::from_owned(bytes);
    font_data.index = index;
    fonts
        .font_data
        .insert("cjk_fallback".to_owned(), Arc::new(font_data));

    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        if let Some(list) = fonts.families.get_mut(&family) {
            list.push("cjk_fallback".to_owned());
        }
    }

    context.set_fonts(fonts);
}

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
    configure_fonts(context);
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
