use eframe::egui;
use std::collections::HashMap;

#[derive(Clone)]
pub struct IconSet {
    textures: HashMap<&'static str, egui::TextureHandle>,
}

impl IconSet {
    pub fn load(ctx: &egui::Context) -> Self {
        let assets: [(&'static str, &'static [u8]); 34] = [
            ("attach", include_bytes!("../assets/icons/attach.rgba")),
            (
                "automations",
                include_bytes!("../assets/icons/automations.rgba"),
            ),
            ("bug", include_bytes!("../assets/icons/bug.rgba")),
            ("chat", include_bytes!("../assets/icons/chat.rgba")),
            ("check", include_bytes!("../assets/icons/check.rgba")),
            (
                "check-circle",
                include_bytes!("../assets/icons/check-circle.rgba"),
            ),
            ("close", include_bytes!("../assets/icons/close.rgba")),
            ("code", include_bytes!("../assets/icons/code.rgba")),
            ("columns", include_bytes!("../assets/icons/columns.rgba")),
            ("cpu", include_bytes!("../assets/icons/cpu.rgba")),
            ("draft", include_bytes!("../assets/icons/draft.rgba")),
            ("folder", include_bytes!("../assets/icons/folder.rgba")),
            ("home", include_bytes!("../assets/icons/home.rgba")),
            ("info", include_bytes!("../assets/icons/info.rgba")),
            ("maximize", include_bytes!("../assets/icons/maximize.rgba")),
            ("menu", include_bytes!("../assets/icons/menu.rgba")),
            ("minimize", include_bytes!("../assets/icons/minimize.rgba")),
            (
                "multi-window",
                include_bytes!("../assets/icons/multi-window.rgba"),
            ),
            ("panel", include_bytes!("../assets/icons/panel.rgba")),
            ("palette", include_bytes!("../assets/icons/palette.rgba")),
            ("plus", include_bytes!("../assets/icons/plus.rgba")),
            ("restore", include_bytes!("../assets/icons/restore.rgba")),
            ("save", include_bytes!("../assets/icons/save.rgba")),
            ("search", include_bytes!("../assets/icons/search.rgba")),
            ("send", include_bytes!("../assets/icons/send.rgba")),
            ("server", include_bytes!("../assets/icons/server.rgba")),
            ("settings", include_bytes!("../assets/icons/settings.rgba")),
            ("shield", include_bytes!("../assets/icons/shield.rgba")),
            (
                "sidebar-collapse",
                include_bytes!("../assets/icons/sidebar-collapse.rgba"),
            ),
            ("spark", include_bytes!("../assets/icons/spark.rgba")),
            ("terminal", include_bytes!("../assets/icons/terminal.rgba")),
            ("trash", include_bytes!("../assets/icons/trash.rgba")),
            ("warning", include_bytes!("../assets/icons/warning.rgba")),
            (
                "window-tabs",
                include_bytes!("../assets/icons/window-tabs.rgba"),
            ),
        ];
        let textures = assets
            .into_iter()
            .map(|(name, bytes)| {
                let image = egui::ColorImage::from_rgba_unmultiplied([48, 48], bytes);
                (
                    name,
                    ctx.load_texture(
                        format!("iconoir-{name}"),
                        image,
                        egui::TextureOptions::LINEAR,
                    ),
                )
            })
            .collect();
        Self { textures }
    }

    pub fn paint(&self, ui: &egui::Ui, name: &str, rect: egui::Rect, tint: egui::Color32) {
        if let Some(texture) = self.textures.get(name) {
            ui.painter().image(
                texture.id(),
                rect,
                egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                tint,
            );
        }
    }

    pub fn label(&self, ui: &mut egui::Ui, name: &str, size: f32, tint: egui::Color32) {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
        self.paint(ui, name, rect.shrink(size * 0.08), tint);
    }

    pub fn button(
        &self,
        ui: &mut egui::Ui,
        name: &str,
        size: f32,
        tint: egui::Color32,
    ) -> egui::Response {
        let (rect, response) =
            ui.allocate_exact_size(egui::vec2(size + 12.0, size + 8.0), egui::Sense::click());
        if response.hovered() {
            ui.painter()
                .rect_filled(rect, 6.0, ui.visuals().widgets.hovered.bg_fill);
        }
        self.paint(
            ui,
            name,
            egui::Rect::from_center_size(rect.center(), egui::vec2(size, size)),
            tint,
        );
        response
    }

    pub fn image(&self, name: &str, size: f32, tint: egui::Color32) -> egui::Image<'static> {
        let texture = self.textures.get(name).expect("known Iconoir icon");
        egui::Image::new(egui::load::SizedTexture::from_handle(texture))
            .fit_to_exact_size(egui::vec2(size, size))
            .tint(tint)
    }

    pub fn button_with_text(
        &self,
        ui: &mut egui::Ui,
        name: &str,
        text: impl Into<egui::WidgetText>,
        color: egui::Color32,
    ) -> egui::Response {
        ui.add(egui::Button::image_and_text(
            self.image(name, 16.0, color),
            text,
        ))
    }
}
