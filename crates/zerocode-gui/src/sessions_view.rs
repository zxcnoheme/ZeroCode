use crate::settings::AppSettings;
use crate::style::{muted_text, SPACE_4, SPACE_8, TEXT, TEXT_MUTED};
use eframe::egui;

struct Session {
    icon: char,
    title: String,
    preview: String,
    date: String,
}

#[derive(Default)]
pub struct SessionsView {
    sessions: Vec<Session>,
}

impl SessionsView {
    /// Список недавних сессий для отображения в сайдбаре
    pub fn ui_sidebar(&mut self, ui: &mut egui::Ui, settings: &AppSettings) {
        let s = &settings.style;

        let demo = vec![
            Session {
                icon: 'F',
                title: "Форк Opencode на Rust д…".to_string(),
                preview: "ZeroCode".to_string(),
                date: "сейчас".to_string(),
            },
            Session {
                icon: 'C',
                title: "Автоматизация проверки…".to_string(),
                preview: "CheckVirus".to_string(),
                date: "1 ч".to_string(),
            },
            Session {
                icon: 'S',
                title: "Сохранение архива про…".to_string(),
                preview: "Internet SAVE ARHIVЕ".to_string(),
                date: "5 ч".to_string(),
            },
            Session {
                icon: 'D',
                title: "Декомпиляция и проверк…".to_string(),
                preview: "RustCopilot".to_string(),
                date: "8 ч".to_string(),
            },
            Session {
                icon: 'V',
                title: "Вирусы и помехи в рели…".to_string(),
                preview: "CheckVirus".to_string(),
                date: "8 ч".to_string(),
            },
            Session {
                icon: 'S',
                title: "Скил каталога анимаци…".to_string(),
                preview: "Монтажник".to_string(),
                date: "8 ч".to_string(),
            },
            Session {
                icon: 'S',
                title: "Спецификация ассистент…".to_string(),
                preview: "google-one-opt-shar…".to_string(),
                date: "23 ч".to_string(),
            },
            Session {
                icon: 'S',
                title: "Спецификация работы ас…".to_string(),
                preview: "deco".to_string(),
                date: "1 д".to_string(),
            },
        ];

        for s in &self.sessions {
            self.session_row(ui, s, settings);
        }
        for s in &demo {
            self.session_row(ui, s, settings);
        }
    }

    fn session_row(&self, ui: &mut egui::Ui, session: &Session, settings: &AppSettings) {
        let s = &settings.style;

        ui.horizontal(|ui| {
            // Иконка сессии в квадрате
            ui.add(
                egui::Button::new(
                    egui::RichText::new(session.icon.to_string())
                        .size(10.0)
                        .color(s.text_secondary),
                )
                .fill(egui::Color32::from_rgb(34, 34, 34))
                .rounding(4.0)
                .min_size(egui::vec2(20.0, 20.0)),
            );
            ui.add_space(SPACE_8);

            ui.vertical(|ui| {
                ui.label(
                    egui::RichText::new(&session.title)
                        .size(s.font_size_body)
                        .color(s.text_main),
                );
                ui.add_space(SPACE_4);
                ui.label(
                    egui::RichText::new(&session.preview)
                        .size(s.font_size_small)
                        .color(s.text_muted),
                );
            });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                muted_text(ui, &session.date);
            });
        });
        ui.add_space(SPACE_8);
    }
}
