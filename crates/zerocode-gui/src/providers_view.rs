use crate::style::{
    card, card_compact, section_title, ACCENT, BG_ELEMENT, BORDER_SUBTLE, RADIUS, SPACE_4, SPACE_8,
    SPACE_10, SPACE_12, SPACE_16, SPACE_24, TEXT, TEXT_MUTED,
};
use eframe::egui;

struct Provider {
    name: String,
    base_url: String,
    api_key: String,
    model: String,
    enabled: bool,
}

#[derive(Default)]
pub struct ProvidersView {
    providers: Vec<Provider>,
    new_name: String,
    new_base_url: String,
    new_api_key: String,
    new_model: String,
    show_add: bool,
}

impl ProvidersView {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        // Заголовок
        ui.heading(
            egui::RichText::new("Провайдеры LLM").color(TEXT).strong(),
        );
        ui.add_space(SPACE_8);
        section_title(
            ui,
            "Подключите API-провайдеры или добавьте свой через OpenAI-совместимый интерфейс.",
        );
        ui.add_space(SPACE_16);

        // Кнопка добавления
        if ui.add(
            egui::Button::new(
                egui::RichText::new("+ Добавить провайдера").color(ACCENT),
            )
            .fill(egui::Color32::TRANSPARENT),
        )
        .clicked()
        {
            self.show_add = true;
        }
        ui.add_space(SPACE_16);

        // Список провайдеров
        if self.providers.is_empty() {
            card(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.add_space(SPACE_24);
                    muted_text(ui, "Провайдеры не добавлены");
                    ui.add_space(SPACE_4);
                    muted_text(ui, "Нажмите «+ Добавить провайдера», чтобы подключить модель.");
                    ui.add_space(SPACE_24);
                });
            });
        } else {
            for (_i, p) in self.providers.iter_mut().enumerate() {
                card_compact(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(
                                egui::RichText::new(&p.name).strong().color(TEXT),
                            );
                            ui.add_space(SPACE_4);
                            muted_text(ui, &p.base_url);
                            ui.add_space(SPACE_4);
                            muted_text(ui, &format!("Модель: {}", &p.model));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.checkbox(&mut p.enabled, "");
                            ui.add_space(SPACE_8);
                            if ui.add(
                                egui::Button::new(
                                    egui::RichText::new("Удалить").color(TEXT_MUTED),
                                )
                                .fill(BG_ELEMENT)
                                .stroke(egui::Stroke::new(1.0_f32, BORDER_SUBTLE))
                                .rounding(RADIUS),
                            )
                            .clicked()
                            {
                                p.name = "__DELETED__".to_string();
                            }
                        });
                    });
                });
                ui.add_space(SPACE_8);
            }
            // Удаляем помеченные
            self.providers.retain(|p| p.name != "__DELETED__");
        }

        ui.add_space(SPACE_24);

        // Форма добавления нового провайдера
        if self.show_add {
            card(ui, |ui| {
                ui.heading(
                    egui::RichText::new("Новый провайдер").color(TEXT).strong(),
                );
                ui.add_space(SPACE_12);

                ui.label("Название:");
                ui.text_edit_singleline(&mut self.new_name);
                ui.add_space(SPACE_10);

                ui.label("Базовый URL (OpenAI-совместимый):");
                ui.text_edit_singleline(&mut self.new_base_url);
                ui.add_space(SPACE_10);

                ui.label("Модель по умолчанию:");
                ui.text_edit_singleline(&mut self.new_model);
                ui.add_space(SPACE_10);

                ui.label("API ключ:");
                ui.add(egui::TextEdit::singleline(&mut self.new_api_key).password(true));
                ui.add_space(SPACE_16);

                ui.horizontal(|ui| {
                    if ui.add(
                        egui::Button::new(
                            egui::RichText::new("Сохранить").color(egui::Color32::WHITE),
                        )
                        .fill(ACCENT)
                        .rounding(RADIUS),
                    )
                    .clicked()
                    {
                        self.providers.push(Provider {
                            name: std::mem::take(&mut self.new_name),
                            base_url: std::mem::take(&mut self.new_base_url),
                            model: std::mem::take(&mut self.new_model),
                            api_key: std::mem::take(&mut self.new_api_key),
                            enabled: true,
                        });
                        self.show_add = false;
                    }
                    ui.add_space(SPACE_10);
                    if ui.add(
                        egui::Button::new(
                            egui::RichText::new("Отмена").color(TEXT_MUTED),
                        )
                        .fill(BG_ELEMENT)
                        .stroke(egui::Stroke::new(1.0_f32, BORDER_SUBTLE))
                        .rounding(RADIUS),
                    )
                    .clicked()
                    {
                        self.show_add = false;
                    }
                });
            });
        }
    }
}

fn muted_text(ui: &mut egui::Ui, text: &str) {
    ui.label(egui::RichText::new(text).color(TEXT_MUTED).small());
}
