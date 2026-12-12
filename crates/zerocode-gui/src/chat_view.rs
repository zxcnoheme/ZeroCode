use crate::app_state::{AppState, ChatMessage};
use crate::icons::IconSet;
use crate::settings::AppSettings;
use eframe::egui;
use std::time::Instant;

#[derive(Default)]
pub struct ChatView {
    last_stream_check: Option<Instant>,
}

impl ChatView {
    /// Полный чат на всю область: пустой hero или лента сообщений с композером снизу.
    pub fn ui(
        &mut self,
        ui: &mut egui::Ui,
        state: &mut AppState,
        settings: &AppSettings,
        icons: &IconSet,
    ) {
        self.check_stream(state, ui.ctx());
        if state.messages.is_empty() {
            self.hero(ui, state, settings, icons);
        } else {
            self.conversation(ui, state, settings, icons, false);
        }
    }

    /// Компактный чат для ячеек сетки, мини-окон и отдельных окон.
    pub fn compact_ui(
        &mut self,
        ui: &mut egui::Ui,
        state: &mut AppState,
        settings: &AppSettings,
        icons: &IconSet,
    ) {
        self.check_stream(state, ui.ctx());
        if state.messages.is_empty() {
            let w = ui.available_width();
            let h = ui.available_height();
            // Композер — обычным потоком под зарезервированной зоной (без bottom_up,
            // иначе Frame композера растягивается на всю высоту).
            let reserve = 142.0;
            let empty_h = (h - reserve).max(60.0);
            ui.allocate_ui_with_layout(
                egui::vec2(w, empty_h),
                egui::Layout::top_down(egui::Align::Center),
                |ui| {
                    ui.add_space((empty_h * 0.32).max(16.0));
                    icons.label(ui, "chat", 24.0, settings.style.text_muted.into_color32());
                    ui.add_space(10.0);
                    ui.label(
                        egui::RichText::new("Начните диалог")
                            .strong()
                            .color(settings.style.text_secondary.into_color32()),
                    );
                    ui.add_space(3.0);
                    ui.label(
                        egui::RichText::new("Задайте вопрос или вставьте код")
                            .small()
                            .color(settings.style.text_muted.into_color32()),
                    );
                },
            );
            ui.add_space(8.0);
            self.composer(ui, state, settings, icons, true);
        } else {
            self.conversation(ui, state, settings, icons, true);
        }
    }

    /// Пустой экран полного чата: заголовок, композер и чипы-подсказки по центру.
    fn hero(
        &mut self,
        ui: &mut egui::Ui,
        state: &mut AppState,
        settings: &AppSettings,
        icons: &IconSet,
    ) {
        let s = &settings.style;
        let w = ui.available_width();
        let h = ui.available_height();
        ui.allocate_ui_with_layout(
            egui::vec2(w, h),
            egui::Layout::top_down(egui::Align::Center),
            |ui| {
                ui.add_space((h * 0.20).max(40.0));
                // Логотип
                let (mark, _) =
                    ui.allocate_exact_size(egui::vec2(54.0, 54.0), egui::Sense::hover());
                ui.painter()
                    .rect_filled(mark, 14.0, s.accent.into_color32().gamma_multiply(0.16));
                ui.painter().text(
                    mark.center(),
                    egui::Align2::CENTER_CENTER,
                    "Z",
                    egui::FontId::proportional(26.0),
                    s.accent.into_color32(),
                );
                ui.add_space(16.0);
                ui.label(
                    egui::RichText::new("Что будем создавать?")
                        .size(30.0)
                        .strong()
                        .color(s.text_main.into_color32()),
                );
                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new(
                        "Опишите задачу — ZeroCode поможет разобраться и написать код.",
                    )
                    .color(s.text_muted.into_color32()),
                );
                ui.add_space(22.0);
                let composer_w = w.min(720.0);
                ui.allocate_ui_with_layout(
                    egui::vec2(composer_w, 0.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        self.composer(ui, state, settings, icons, false);
                    },
                );
                ui.add_space(18.0);
                // Чипы-подсказки
                let suggestions = [
                    ("code", "Объясни код в проекте"),
                    ("bug", "Найди и исправь ошибку"),
                    ("spark", "Добавь новую функцию"),
                ];
                let card_w = 176.0;
                let gap = 8.0;
                ui.allocate_ui_with_layout(
                    egui::vec2(card_w * 3.0 + gap * 2.0, 52.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        for (icon, suggestion) in suggestions {
                            let (rect, response) = ui.allocate_exact_size(
                                egui::vec2(card_w, 52.0),
                                egui::Sense::click(),
                            );
                            let fill = if response.hovered() {
                                blend(
                                    s.element_bg.into_color32(),
                                    s.text_main.into_color32(),
                                    0.10,
                                )
                            } else {
                                s.background.into_color32()
                            };
                            ui.painter().rect_filled(rect, 10.0, fill);
                            ui.painter().rect_stroke(
                                rect,
                                10.0,
                                egui::Stroke::new(1.0_f32, s.border_subtle.into_color32()),
                            );
                            icons.paint(
                                ui,
                                icon,
                                egui::Rect::from_center_size(
                                    egui::pos2(rect.left() + 24.0, rect.center().y),
                                    egui::vec2(18.0, 18.0),
                                ),
                                s.text_secondary.into_color32(),
                            );
                            ui.painter().text(
                                egui::pos2(rect.left() + 42.0, rect.center().y),
                                egui::Align2::LEFT_CENTER,
                                suggestion,
                                egui::FontId::proportional(11.5),
                                s.text_secondary.into_color32(),
                            );
                            if response
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                            {
                                state.input_text = suggestion.to_string();
                            }
                        }
                    },
                );
            },
        );
    }

    /// Лента сообщений + композер снизу.
    fn conversation(
        &mut self,
        ui: &mut egui::Ui,
        state: &mut AppState,
        settings: &AppSettings,
        icons: &IconSet,
        compact: bool,
    ) {
        let s = &settings.style;
        let width = ui.available_width();
        let max_w = if compact {
            width - 16.0
        } else {
            width.min(760.0)
        };

        // ScrollArea не должна занимать место композера: делим высоту вручную —
        // сообщения сверху, композер снизу в зарезервированной полосе.
        let total_h = ui.available_height();
        let reserve = if compact { 150.0 } else { 162.0 };
        let scroll_h = (total_h - reserve).max(60.0);
        ui.allocate_ui_with_layout(
            egui::vec2(width, scroll_h),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                egui::ScrollArea::vertical()
                    .stick_to_bottom(true)
                    .auto_shrink([false; 2])
                    .show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(14.0);
                            ui.scope(|ui| {
                                ui.set_max_width(max_w.max(120.0));
                                for message in &state.messages {
                                    self.message_ui(ui, message, settings, icons);
                                    ui.add_space(14.0);
                                }
                                if state.streaming
                                    && state.messages.last().map(|m| m.role.as_str())
                                        != Some("assistant")
                                {
                                    ui.horizontal(|ui| {
                                        icons.label(ui, "spark", 16.0, s.accent.into_color32());
                                        ui.label(
                                            egui::RichText::new("Думаю…")
                                                .color(s.text_muted.into_color32()),
                                        );
                                    });
                                    ui.add_space(6.0);
                                }
                                self.error_card(ui, state, settings, icons);
                                ui.add_space(20.0);
                            });
                        });
                    });
            },
        );

        // Обычный поток: подсказка над композером, сам композер по центру ленты.
        // Центрирование — через allocate с top_down(Center): horizontal/vertical_centered
        // здесь дают неверный результат внутри Frame.
        if !compact {
            ui.allocate_ui_with_layout(
                egui::vec2(width, 18.0),
                egui::Layout::top_down(egui::Align::Center),
                |ui| {
                    ui.label(
                        egui::RichText::new("Enter — отправить · Shift+Enter — перенос строки")
                            .small()
                            .color(s.text_muted.into_color32()),
                    );
                },
            );
            ui.add_space(6.0);
        }
        let rest_h = ui.available_height();
        ui.allocate_ui_with_layout(
            egui::vec2(width, rest_h),
            egui::Layout::top_down(egui::Align::Center),
            |ui| {
                let composer_w = if compact { width } else { width.min(760.0) };
                ui.scope(|ui| {
                    ui.set_max_width(composer_w);
                    ui.set_width(composer_w);
                    self.composer(ui, state, settings, icons, compact);
                });
            },
        );
    }

    fn error_card(
        &self,
        ui: &mut egui::Ui,
        state: &AppState,
        settings: &AppSettings,
        icons: &IconSet,
    ) {
        let Some(error) = &state.last_error else {
            return;
        };
        let s = &settings.style;
        let error_color = s.error.into_color32();
        egui::Frame::none()
            .fill(error_color.gamma_multiply(0.14))
            .stroke(egui::Stroke::new(1.0_f32, error_color.gamma_multiply(0.45)))
            .rounding(8.0)
            .inner_margin(egui::Margin::symmetric(10.0, 8.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    icons.label(ui, "warning", 15.0, error_color);
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new("Не удалось получить ответ")
                                .small()
                                .strong()
                                .color(s.text_main.into_color32()),
                        );
                        ui.label(egui::RichText::new(error).small().color(error_color));
                        ui.label(
                            egui::RichText::new("Проверьте провайдера и модель в настройках.")
                                .small()
                                .color(s.text_muted.into_color32()),
                        );
                    });
                });
            });
    }

    /// Композер сообщения: текстовое поле и ряд контролов.
    fn composer(
        &mut self,
        ui: &mut egui::Ui,
        state: &mut AppState,
        settings: &AppSettings,
        icons: &IconSet,
        compact: bool,
    ) {
        let s = &settings.style;
        let accent_bg = s.background.into_color32();
        let mut send = false;

        egui::Frame::none()
            .fill(s.element_bg.into_color32())
            .stroke(egui::Stroke::new(1.0_f32, s.border_subtle.into_color32()))
            .rounding(14.0)
            .inner_margin(egui::Margin::symmetric(12.0, 10.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let text_response = ui.add_sized(
                    [ui.available_width(), 44.0],
                    egui::TextEdit::multiline(&mut state.input_text)
                        .hint_text("Спроси что угодно, / — команды, @ — контекст…")
                        .desired_rows(2)
                        .frame(false)
                        .text_color(s.text_main.into_color32()),
                );
                if text_response.has_focus()
                    && ui.input(|i| i.key_pressed(egui::Key::Enter))
                    && !ui.input(|i| i.modifiers.shift)
                {
                    text_response.surrender_focus();
                    send = true;
                }

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    // Вложение (пока заглушка)
                    if icons
                        .button(ui, "attach", 16.0, s.text_muted.into_color32())
                        .on_hover_text("Прикрепить файл (скоро)")
                        .clicked()
                    {
                        state.last_error = Some("Вложение файлов пока не поддерживается".into());
                    }
                    ui.add_space(4.0);

                    if !compact {
                        // Выбор провайдера/модели
                        let label = active_model_label(state);
                        egui::ComboBox::from_id_salt("composer_model")
                            .selected_text(
                                egui::RichText::new(label)
                                    .small()
                                    .color(s.text_secondary.into_color32()),
                            )
                            .width(200.0)
                            .show_ui(ui, |ui| {
                                let enabled: Vec<(String, String)> = state
                                    .settings
                                    .providers
                                    .iter()
                                    .filter(|p| p.enabled)
                                    .map(|p| (p.name.clone(), p.model.clone()))
                                    .collect();
                                for (name, model) in &enabled {
                                    let text = if model.is_empty() {
                                        name.clone()
                                    } else {
                                        format!("{} · {}", name, model)
                                    };
                                    let selected = state
                                        .settings
                                        .selected_provider
                                        .as_ref()
                                        .map_or(false, |n| n == name);
                                    if ui.selectable_label(selected, text).clicked() {
                                        state.settings.selected_provider = Some(name.clone());
                                        state.settings.selected_model = model.clone();
                                        state.refresh_llm_client();
                                        state.settings.save();
                                    }
                                }
                            });
                        ui.add_space(4.0);

                        // Режим Build/Plan
                        for mode in ["Build", "Plan"] {
                            let selected = state.build_mode == mode;
                            let fill = if selected {
                                s.accent.into_color32().gamma_multiply(0.16)
                            } else {
                                egui::Color32::TRANSPARENT
                            };
                            let (rect, response) = ui
                                .allocate_exact_size(egui::vec2(46.0, 24.0), egui::Sense::click());
                            let fill = if response.hovered() && !selected {
                                blend(
                                    s.element_bg.into_color32(),
                                    s.text_main.into_color32(),
                                    0.10,
                                )
                            } else {
                                fill
                            };
                            ui.painter().rect_filled(rect, 7.0, fill);
                            ui.painter().text(
                                rect.center(),
                                egui::Align2::CENTER_CENTER,
                                mode,
                                egui::FontId::proportional(11.0),
                                if selected {
                                    s.accent.into_color32()
                                } else {
                                    s.text_secondary.into_color32()
                                },
                            );
                            if response
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                            {
                                state.build_mode = mode.to_string();
                            }
                        }
                    } else {
                        ui.label(
                            egui::RichText::new(active_model_label(state))
                                .small()
                                .color(s.text_muted.into_color32()),
                        );
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let can_send = !state.input_text.trim().is_empty() && !state.streaming;
                        let (rect, response) =
                            ui.allocate_exact_size(egui::vec2(34.0, 34.0), egui::Sense::click());
                        let fill = if can_send {
                            s.accent.into_color32()
                        } else {
                            blend(
                                s.element_bg.into_color32(),
                                s.text_main.into_color32(),
                                0.12,
                            )
                        };
                        ui.painter().rect_filled(rect, 999.0, fill);
                        icons.paint(
                            ui,
                            "send",
                            egui::Rect::from_center_size(rect.center(), egui::vec2(16.0, 16.0)),
                            if can_send {
                                accent_bg
                            } else {
                                s.text_muted.into_color32()
                            },
                        );
                        if response
                            .on_hover_cursor(if can_send {
                                egui::CursorIcon::PointingHand
                            } else {
                                egui::CursorIcon::Default
                            })
                            .on_hover_text("Отправить")
                            .clicked()
                            && can_send
                        {
                            send = true;
                        }
                    });
                });
            });

        if send {
            self.send_message(state);
        }
    }

    fn message_ui(
        &self,
        ui: &mut egui::Ui,
        message: &ChatMessage,
        settings: &AppSettings,
        icons: &IconSet,
    ) {
        let s = &settings.style;
        if message.role == "user" {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                egui::Frame::none()
                    .fill(s.accent.into_color32().gamma_multiply(0.16))
                    .stroke(egui::Stroke::new(
                        1.0_f32,
                        s.accent.into_color32().gamma_multiply(0.35),
                    ))
                    .rounding(14.0)
                    .inner_margin(egui::Margin::symmetric(14.0, 10.0))
                    .show(ui, |ui| {
                        ui.set_max_width((ui.available_width() * 0.82).max(80.0));
                        ui.label(
                            egui::RichText::new(&message.content).color(s.text_main.into_color32()),
                        );
                    });
            });
        } else {
            ui.horizontal(|ui| {
                egui::Frame::none()
                    .fill(s.accent.into_color32().gamma_multiply(0.20))
                    .rounding(9.0)
                    .inner_margin(egui::Margin::same(7.0))
                    .show(ui, |ui| {
                        icons.label(ui, "spark", 16.0, s.accent.into_color32());
                    });
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new("ZeroCode")
                            .small()
                            .strong()
                            .color(s.text_secondary.into_color32()),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(&message.content).color(s.text_main.into_color32()),
                    );
                });
            });
        }
    }

    fn send_message(&mut self, state: &mut AppState) {
        let text = state.input_text.trim().to_string();
        if text.is_empty() || state.streaming {
            return;
        }
        if !state.settings.providers.iter().any(|p| p.enabled) {
            state.last_error = Some(
                "Подключите провайдера в разделе «Настройки → Провайдеры» перед отправкой.".into(),
            );
            return;
        }
        state.add_user_message(text);
        state.input_text.clear();
        state.streaming = true;
        state.last_error = None;
        if state.stream_rx.is_none() {
            state.init_stream_channels();
        }
        let Some(client) = state.llm_client.clone() else {
            state.streaming = false;
            state.last_error = Some("LLM клиент не инициализирован".into());
            return;
        };
        let messages: Vec<crate::llm_client::ChatMessage> = state
            .messages
            .iter()
            .map(|m| crate::llm_client::ChatMessage {
                role: m.role.clone(),
                content: m.content.clone(),
            })
            .collect();
        let Some(tx) = state.stream_tx.take() else {
            state.streaming = false;
            state.last_error = Some("Не удалось открыть канал ответа".into());
            return;
        };
        std::thread::spawn(move || {
            let runtime = match tokio::runtime::Runtime::new() {
                Ok(runtime) => runtime,
                Err(error) => {
                    let _ = tx.send(format!("[ERROR: Не удалось запустить сеть: {error}]"));
                    return;
                }
            };
            runtime.block_on(async move {
                client.start_streaming(messages, tx);
            });
        });
    }

    fn check_stream(&mut self, state: &mut AppState, ctx: &egui::Context) {
        let mut finished = false;
        if let Some(rx) = &state.stream_rx {
            while let Ok(fragment) = rx.try_recv() {
                if fragment.starts_with("[ERROR:") {
                    state.last_error = Some(
                        fragment
                            .trim_start_matches("[ERROR:")
                            .trim_end_matches(']')
                            .trim()
                            .to_string(),
                    );
                    finished = true;
                } else if fragment.is_empty() {
                    finished = true;
                } else if let Some(last) =
                    state.messages.last_mut().filter(|m| m.role == "assistant")
                {
                    last.content.push_str(&fragment);
                } else {
                    state.messages.push(ChatMessage {
                        role: "assistant".into(),
                        content: fragment,
                        model: state.settings.selected_provider.clone(),
                    });
                }
                ctx.request_repaint();
            }
        }
        if finished {
            state.streaming = false;
            if state.stream_tx.is_none() {
                state.init_stream_channels();
            }
        }
        let now = Instant::now();
        if self
            .last_stream_check
            .map_or(true, |last| now.duration_since(last).as_millis() > 50)
        {
            self.last_stream_check = Some(now);
            if state.streaming {
                ctx.request_repaint_after(std::time::Duration::from_millis(50));
            }
        }
    }
}

fn active_model_label(state: &AppState) -> String {
    match state.get_active_provider() {
        Some(p) => {
            if p.model.is_empty() {
                if p.name.is_empty() {
                    "модель не выбрана".to_string()
                } else {
                    p.name.clone()
                }
            } else {
                format!("{} · {}", p.name, p.model)
            }
        }
        None => "модель не выбрана".to_string(),
    }
}

fn blend(a: egui::Color32, b: egui::Color32, amount: f32) -> egui::Color32 {
    let amount = amount.clamp(0.0, 1.0);
    egui::Color32::from_rgb(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * amount) as u8,
        (a.g() as f32 + (b.g() as f32 - a.g() as f32) * amount) as u8,
        (a.b() as f32 + (b.b() as f32 - a.b() as f32) * amount) as u8,
    )
}
