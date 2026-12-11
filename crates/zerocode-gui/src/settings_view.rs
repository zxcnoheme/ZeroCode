use crate::style::{
    card, section_title, ACCENT, BG_ELEMENT, BORDER, BORDER_SUBTLE, RADIUS, SPACE_8, SPACE_10,
    SPACE_12, SPACE_16, SPACE_24, TEXT, TEXT_MUTED,
};
use eframe::egui;

#[derive(Default, Clone, Copy, PartialEq)]
enum Theme {
    #[default]
    Dark,
    System,
}

impl Theme {
    fn label(&self) -> &'static str {
        match self {
            Theme::Dark => "Тёмная",
            Theme::System => "Как в системе",
        }
    }
}

#[derive(Default)]
pub struct SettingsView {
    theme: Theme,
    language: String,
    auto_save: bool,
    streaming: bool,
}

impl SettingsView {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading(
            egui::RichText::new("Настройки").color(TEXT).strong(),
        );
        ui.add_space(SPACE_24);

        // Внешний вид
        card(ui, |ui| {
            ui.label(
                egui::RichText::new("Внешний вид").strong().color(TEXT),
            );
            ui.add_space(SPACE_12);

            ui.label("Тема оформления:");
            egui::ComboBox::new("theme_select", self.theme.label())
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut self.theme,
                        Theme::Dark,
                        Theme::Dark.label(),
                    );
                    ui.selectable_value(
                        &mut self.theme,
                        Theme::System,
                        Theme::System.label(),
                    );
                });
            ui.add_space(SPACE_16);

            ui.label("Язык:");
            egui::ComboBox::new("lang_select", &self.language)
                .show_ui(ui, |ui| {
                    ui.selectable_value(
                        &mut self.language,
                        "Русский".to_string(),
                        "Русский",
                    );
                    ui.selectable_value(
                        &mut self.language,
                        "English".to_string(),
                        "English",
                    );
                });
        });
        ui.add_space(SPACE_16);

        // Поведение
        card(ui, |ui| {
            ui.label(
                egui::RichText::new("Поведение").strong().color(TEXT),
            );
            ui.add_space(SPACE_12);

            ui.horizontal(|ui| {
                ui.checkbox(&mut self.auto_save, "Автосохранение чатов");
            });
            ui.add_space(SPACE_10);

            ui.horizontal(|ui| {
                ui.checkbox(
                    &mut self.streaming,
                    "Потоковые ответы (печать в реальном времени)",
                );
            });
        });
        ui.add_space(SPACE_16);

        // О приложении
        card(ui, |ui| {
            ui.label(
                egui::RichText::new("О приложении").strong().color(TEXT),
            );
            ui.add_space(SPACE_12);
            muted_text(ui, "ZeroCode — клиент для общения с ИИ на чистом Rust.");
            ui.add_space(SPACE_8);
            muted_text(ui, "Версия 0.1.0");
        });
    }
}

fn muted_text(ui: &mut egui::Ui, text: &str) {
    ui.label(egui::RichText::new(text).color(TEXT_MUTED).small());
}
