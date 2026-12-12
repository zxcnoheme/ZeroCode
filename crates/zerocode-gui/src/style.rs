use crate::settings::GlobalStyle;
use eframe::egui;

/// Применить палитру пользователя к стилю egui.
/// База — тёмная тема egui, все цвета берутся из GlobalStyle,
/// чтобы предпросмотр в настройках совпадал с остальным интерфейсом.
pub fn apply_style(ctx: &egui::Context, palette: &GlobalStyle) {
    let bg = palette.background.into_color32();
    let panel = palette.panel_bg.into_color32();
    let element = palette.element_bg.into_color32();
    let text = palette.text_main.into_color32();
    let secondary = palette.text_secondary.into_color32();
    let accent = palette.accent.into_color32();
    let border_subtle = palette.border_subtle.into_color32();
    let border_active = palette.border_active.into_color32();
    let density = palette.density.clamp(0.75, 1.25);
    let radius = palette.radius.clamp(4.0, 16.0);

    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::dark();
    style.visuals.window_fill = bg;
    style.visuals.panel_fill = panel;
    style.visuals.extreme_bg_color = bg;
    style.visuals.faint_bg_color = element;
    style.visuals.code_bg_color = element;
    style.visuals.hyperlink_color = accent;
    style.visuals.window_stroke = egui::Stroke::new(1.0_f32, border_subtle);
    style.visuals.window_rounding = radius.into();
    style.visuals.menu_rounding = (radius * 0.9).into();
    style.visuals.selection.bg_fill = accent.gamma_multiply(0.45);
    style.visuals.selection.stroke = egui::Stroke::new(1.0_f32, text);
    style.visuals.text_cursor.stroke = egui::Stroke::new(1.5_f32, accent);

    let w = &mut style.visuals.widgets;
    w.noninteractive.bg_fill = element;
    w.noninteractive.weak_bg_fill = element;
    w.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, text);
    w.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, border_subtle);

    w.inactive.bg_fill = blend(element, text, 0.14);
    w.inactive.weak_bg_fill = element;
    w.inactive.fg_stroke = egui::Stroke::new(1.0_f32, secondary);
    w.inactive.bg_stroke = egui::Stroke::new(1.0_f32, border_subtle);

    // Ползунок скроллбара рисуется через bg_fill виджетов (foreground_color = false),
    // поэтому эти значения задают его спокойный нейтральный цвет.
    w.hovered.bg_fill = blend(element, text, 0.24);
    w.hovered.weak_bg_fill = blend(element, text, 0.08);
    w.hovered.fg_stroke = egui::Stroke::new(1.0_f32, text);
    w.hovered.bg_stroke = egui::Stroke::new(1.0_f32, border_active);

    w.active.bg_fill = blend(element, text, 0.32);
    w.active.weak_bg_fill = blend(element, text, 0.14);
    w.active.fg_stroke = egui::Stroke::new(1.0_f32, text);
    w.active.bg_stroke = egui::Stroke::new(1.0_f32, accent.gamma_multiply(0.7));

    for widget in [
        &mut w.noninteractive,
        &mut w.inactive,
        &mut w.hovered,
        &mut w.active,
        &mut w.open,
    ] {
        widget.rounding = (radius * 0.66).into();
    }

    style.spacing.item_spacing = egui::vec2(8.0, 8.0) * density;
    style.spacing.button_padding = egui::vec2(12.0, 8.0) * density;
    style.spacing.interact_size = egui::vec2(36.0, 30.0) * density;
    style.spacing.scroll.bar_width = 6.0;
    style.spacing.scroll.bar_inner_margin = 3.0;
    style.spacing.scroll.bar_outer_margin = 2.0;
    style.spacing.scroll.floating = true;
    style.spacing.scroll.foreground_color = false;
    // Прозрачный ползунок в покое, нейтральный при наведении — без белых полос.
    style.spacing.scroll.dormant_handle_opacity = 0.0;
    style.spacing.scroll.active_handle_opacity = 0.55;
    style.spacing.scroll.interact_handle_opacity = 0.9;
    style.spacing.scroll.dormant_background_opacity = 0.0;
    style.spacing.scroll.active_background_opacity = 0.25;
    style.spacing.scroll.interact_background_opacity = 0.35;

    let body = palette.font_size_body.clamp(12.0, 18.0);
    if let Some(s) = style.text_styles.get_mut(&egui::TextStyle::Body) {
        s.size = body;
    }
    if let Some(s) = style.text_styles.get_mut(&egui::TextStyle::Small) {
        s.size = (body * 0.84).max(10.0);
    }
    if let Some(s) = style.text_styles.get_mut(&egui::TextStyle::Heading) {
        s.size = palette.font_size_heading.clamp(16.0, 28.0);
    }
    if let Some(s) = style.text_styles.get_mut(&egui::TextStyle::Button) {
        s.size = body;
    }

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
