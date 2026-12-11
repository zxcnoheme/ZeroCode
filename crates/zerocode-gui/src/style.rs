use crate::settings::GlobalStyle;
use eframe::egui;

/// Семантические цвета — стиль оригинального Opencode (opencode.json preset)
pub const BG: egui::Color32 = egui::Color32::from_rgb(18, 18, 18);
pub const BG_PANEL: egui::Color32 = egui::Color32::from_rgb(23, 23, 23);
pub const BG_ELEMENT: egui::Color32 = egui::Color32::from_rgb(30, 30, 30);
pub const BORDER: egui::Color32 = egui::Color32::from_rgb(55, 55, 55);
pub const BORDER_ACTIVE: egui::Color32 = egui::Color32::from_rgb(76, 76, 76);
pub const BORDER_SUBTLE: egui::Color32 = egui::Color32::from_rgb(43, 43, 43);
pub const TEXT: egui::Color32 = egui::Color32::from_rgb(0xee, 0xee, 0xee); // darkStep12 — основной текст
pub const TEXT_MUTED: egui::Color32 = egui::Color32::from_rgb(0x9a, 0x9a, 0x9a);
pub const PRIMARY: egui::Color32 = egui::Color32::from_rgb(0xfa, 0xb2, 0x83); // darkStep9 — акцент пользователя (персиковый)
pub const SECONDARY: egui::Color32 = egui::Color32::from_rgb(0x5c, 0x9c, 0xf5); // darkSecondary — синий
pub const ACCENT: egui::Color32 = egui::Color32::from_rgb(0xe3, 0xa4, 0x7d);
pub const ERROR: egui::Color32 = egui::Color32::from_rgb(0xe0, 0x6c, 0x75); // darkRed
pub const SUCCESS: egui::Color32 = egui::Color32::from_rgb(0x7f, 0xd8, 0x8f); // darkGreen
pub const WARNING: egui::Color32 = egui::Color32::from_rgb(0xf5, 0xa7, 0x42); // darkOrange

/// Шкала отступов (база 4px)
pub const SPACE_4: f32 = 4.0;
pub const SPACE_8: f32 = 8.0;
pub const SPACE_10: f32 = 10.0;
pub const SPACE_12: f32 = 12.0;
pub const SPACE_16: f32 = 16.0;
pub const SPACE_20: f32 = 20.0;
pub const SPACE_24: f32 = 24.0;
pub const SPACE_32: f32 = 32.0;

/// Типографическая шкала
pub const TEXT_SIZE_BODY: f32 = 13.0;
pub const TEXT_SIZE_SMALL: f32 = 11.0;
pub const TEXT_SIZE_MEDIUM: f32 = 14.0;
pub const TEXT_SIZE_HEADING: f32 = 18.0;
pub const TEXT_SIZE_DISPLAY: f32 = 64.0; // для водяного знака логотипа

pub const RADIUS: f32 = 6.0; // скругление как в опенкоде

/// Применить тёмную тему Opencode к стилю egui
pub fn apply_opencode_style(ctx: &egui::Context, palette: &GlobalStyle) {
    let bg = palette.background.into_color32();
    let panel = palette.panel_bg.into_color32();
    let element = palette.element_bg.into_color32();
    let text = palette.text_main.into_color32();
    let secondary = palette.text_secondary.into_color32();
    let accent = palette.accent.into_color32();
    let density = palette.density.clamp(0.75, 1.25);
    let mut style = (*ctx.style()).clone();
    // Start from egui's dark theme; otherwise weak widget fills come from the
    // system (light) theme and buttons/checkboxes render as light grey blocks.
    style.visuals = egui::Visuals::dark();
    style.visuals.window_fill = bg;
    style.visuals.panel_fill = panel;
    style.visuals.extreme_bg_color = element;
    style.visuals.faint_bg_color = element;
    style.visuals.code_bg_color = element;
    style.visuals.widgets.noninteractive.bg_fill = element;
    style.visuals.widgets.noninteractive.weak_bg_fill = element;
    style.visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, text);
    style.visuals.widgets.inactive.bg_fill = element;
    style.visuals.widgets.inactive.weak_bg_fill = element;
    style.visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, secondary);
    let hover = blend(element, text, 0.08);
    let active = blend(element, text, 0.14);
    style.visuals.widgets.hovered.bg_fill = hover;
    style.visuals.widgets.hovered.weak_bg_fill = hover;
    style.visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0_f32, text);
    style.visuals.widgets.active.bg_fill = active;
    style.visuals.widgets.active.weak_bg_fill = active;
    style.visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0_f32, text);
    style.visuals.selection.bg_fill = accent;
    style.visuals.selection.stroke = egui::Stroke::new(1.0_f32, text);
    style.visuals.window_rounding = palette.radius.clamp(4.0, 16.0).into();
    for widget in [
        &mut style.visuals.widgets.noninteractive,
        &mut style.visuals.widgets.inactive,
        &mut style.visuals.widgets.hovered,
        &mut style.visuals.widgets.active,
        &mut style.visuals.widgets.open,
    ] {
        widget.rounding = (palette.radius.clamp(4.0, 16.0) * 0.66).into();
    }
    style.visuals.hyperlink_color = SECONDARY;
    style.spacing.item_spacing = egui::vec2(SPACE_8, SPACE_8) * density;
    style.spacing.button_padding = egui::vec2(SPACE_12, SPACE_8) * density;
    style.spacing.interact_size = egui::vec2(36.0, 36.0) * density;
    style
        .text_styles
        .get_mut(&egui::TextStyle::Body)
        .unwrap()
        .size = palette.font_size_body.clamp(12.0, 18.0);
    style
        .text_styles
        .get_mut(&egui::TextStyle::Small)
        .unwrap()
        .size = (palette.font_size_body.clamp(12.0, 18.0) * 0.84).max(10.0);
    style
        .text_styles
        .get_mut(&egui::TextStyle::Heading)
        .unwrap()
        .size = palette.font_size_heading.clamp(16.0, 28.0);
    ctx.set_style(style);
}

fn blend(a: egui::Color32, b: egui::Color32, amount: f32) -> egui::Color32 {
    let amount = amount.clamp(0.0, 1.0);
    egui::Color32::from_rgb(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * amount) as u8,
        (a.g() as f32 + (b.g() as f32 - a.g() as f32) * amount) as u8,
        (a.b() as f32 + (b.b() as f32 - a.b() as f32) * amount) as u8,
    )
}

/// Карточка в стиле Opencode
pub fn card(ui: &mut egui::Ui, contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::none()
        .fill(BG_ELEMENT)
        .rounding(RADIUS)
        .stroke(egui::Stroke::new(1.0_f32, BORDER))
        .inner_margin(egui::Margin::same(SPACE_12))
        .show(ui, contents);
}

/// Небольшая карточка без отступа
pub fn card_compact(ui: &mut egui::Ui, contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::none()
        .fill(BG_ELEMENT)
        .rounding(RADIUS)
        .stroke(egui::Stroke::new(1.0_f32, BORDER_SUBTLE))
        .inner_margin(egui::Margin::same(SPACE_8))
        .show(ui, contents);
}

/// Текст main
pub fn main_text(ui: &mut egui::Ui, text: &str) {
    ui.label(egui::RichText::new(text).color(TEXT));
}

/// Текст muted
pub fn muted_text(ui: &mut egui::Ui, text: &str) {
    ui.label(egui::RichText::new(text).color(TEXT_MUTED).small());
}

/// Пузырь сообщения в стиле Opencode
pub fn message_bubble(
    ui: &mut egui::Ui,
    fill: egui::Color32,
    stroke: egui::Stroke,
    contents: impl FnOnce(&mut egui::Ui),
) {
    egui::Frame::none()
        .fill(fill)
        .rounding(RADIUS)
        .stroke(stroke)
        .inner_margin(egui::Margin::same(SPACE_8))
        .show(ui, contents);
}

/// Кнопка верхней панели (иконка)
pub fn topbar_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(
        egui::Button::new(egui::RichText::new(text).size(16.0).color(TEXT_MUTED))
            .fill(BG_ELEMENT)
            .stroke(egui::Stroke::new(1.0_f32, BORDER_SUBTLE))
            .rounding(RADIUS / 2.0),
    )
}

/// Кнопка управления окном
pub fn window_button(ui: &mut egui::Ui, text: &str, color: egui::Color32) -> egui::Response {
    ui.add(
        egui::Button::new(egui::RichText::new(text).size(16.0).color(color))
            .fill(BG_ELEMENT)
            .stroke(egui::Stroke::new(1.0_f32, BORDER_SUBTLE))
            .rounding(RADIUS / 2.0),
    )
}
