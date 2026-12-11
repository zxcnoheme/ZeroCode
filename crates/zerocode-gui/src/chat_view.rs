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
    pub fn compact_ui(
        &mut self,
        ui: &mut egui::Ui,
        state: &mut AppState,
        settings: &AppSettings,
        icons: &IconSet,
    ) {
        self.check_stream(state, ui.ctx());
        if state.messages.is_empty() {
            ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                self.composer(ui, state, settings, icons);
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    icons.label(ui, "spark", 14.0, settings.style.accent.into_color32());
                    ui.label(
                        egui::RichText::new("Напишите запрос — ответ появится здесь")
                            .small()
                            .color(settings.style.text_muted.into_color32()),
                    );
                });
            });
            return;
        }

        let width = ui.available_width();
        let settings_style = &settings.style;
        egui::ScrollArea::vertical()
            .stick_to_bottom(true)
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                ui.set_width(width);
                for message in &state.messages {
                    self.message_ui(ui, message, settings, icons);
                    ui.add_space(10.0);
                }
                if let Some(error) = &state.last_error {
                    ui.label(
                        egui::RichText::new(error)
                            .small()
                            .color(settings_style.error.into_color32()),
                    );
                }
            });
        ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
            self.composer(ui, state, settings, icons);
        });
    }

    pub fn composer(
        &mut self,
        ui: &mut egui::Ui,
        state: &mut AppState,
        settings: &AppSettings,
        icons: &IconSet,
    ) {
        self.check_stream(state, ui.ctx());
        let s = &settings.style;
        egui::Frame::none()
            .fill(s.element_bg.into_color32())
            .stroke(egui::Stroke::new(1.0_f32, s.border_subtle.into_color32()))
            .rounding(14.0)
            .inner_margin(egui::Margin::same(12.0))
            .show(ui, |ui| {
                ui.set_min_height(116.0);
                let response = ui.add_sized(
                    [ui.available_width(), 48.0],
                    egui::TextEdit::multiline(&mut state.input_text)
                        .hint_text("Спроси что угодно, / — команды, @ — контекст…")
                        .desired_rows(2)
                        .frame(false)
                        .text_color(s.text_main.into_color32()),
                );
                let enter_pressed =
                    ui.input(|input| input.key_pressed(egui::Key::Enter) && !input.modifiers.shift);
                if enter_pressed && response.has_focus() && !state.streaming {
                    self.send_message(state);
                }
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if icons
                        .button(ui, "attach", 16.0, s.text_secondary.into_color32())
                        .on_hover_text("Вложения — скоро")
                        .clicked()
                    {
                        state.last_error = Some("Добавление файлов пока не реализовано".into());
                    }

                    egui::ComboBox::from_id_salt("build_mode")
                        .selected_text(
                            egui::RichText::new(&state.build_mode)
                                .color(s.text_main.into_color32()),
                        )
                        .width(92.0)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut state.build_mode, "Build".into(), "Build");
                            ui.selectable_value(&mut state.build_mode, "Plan".into(), "Plan");
                        });

                    let selected_provider = state.settings.selected_provider.clone();
                    let active_provider = state.settings.providers.iter().find(|p| {
                        p.enabled
                            && selected_provider
                                .as_ref()
                                .map_or(true, |name| name == &p.name)
                    });
                    let provider_name = active_provider
                        .map(|p| p.name.clone())
                        .unwrap_or_else(|| "Модель".into());
                    let model_name = active_provider
                        .map(|p| p.model.clone())
                        .unwrap_or_else(|| state.get_selected_model());
                    egui::ComboBox::from_id_salt("model_picker")
                        .selected_text(
                            egui::RichText::new(format!("{} · {}", provider_name, model_name))
                                .color(s.text_main.into_color32()),
                        )
                        .width(190.0)
                        .show_ui(ui, |ui| {
                            let providers: Vec<(String, String)> = state
                                .settings
                                .providers
                                .iter()
                                .filter(|p| p.enabled)
                                .map(|p| (p.name.clone(), p.model.clone()))
                                .collect();
                            for (name, model) in providers {
                                let label = format!("{} · {}", name, model);
                                if ui
                                    .selectable_label(
                                        state.settings.selected_provider.as_deref() == Some(&name),
                                        label,
                                    )
                                    .clicked()
                                {
                                    state.settings.selected_provider = Some(name);
                                    state.settings.selected_model = model;
                                    state.settings.save();
                                    state.refresh_llm_client();
                                }
                            }
                            if state.settings.providers.iter().all(|p| !p.enabled) {
                                ui.label(
                                    egui::RichText::new("Добавьте провайдера в настройках")
                                        .small()
                                        .color(s.text_muted.into_color32()),
                                );
                            }
                        });

                    egui::ComboBox::from_id_salt("effort_mode")
                        .selected_text(
                            egui::RichText::new(&state.effort_mode)
                                .color(s.text_main.into_color32()),
                        )
                        .width(72.0)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut state.effort_mode, "High".into(), "High");
                            ui.selectable_value(&mut state.effort_mode, "Medium".into(), "Medium");
                            ui.selectable_value(&mut state.effort_mode, "Low".into(), "Low");
                        });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let can_send = !state.input_text.trim().is_empty() && !state.streaming;
                        let color = if can_send {
                            s.accent.into_color32()
                        } else {
                            s.border_active.into_color32()
                        };
                        if ui
                            .add_sized(
                                [34.0, 32.0],
                                egui::Button::image(icons.image(
                                    "send",
                                    17.0,
                                    if can_send {
                                        s.background.into_color32()
                                    } else {
                                        s.text_secondary.into_color32()
                                    },
                                ))
                                .fill(color),
                            )
                            .clicked()
                            && can_send
                        {
                            self.send_message(state);
                        }
                        if state.streaming {
                            ui.label(
                                egui::RichText::new("Ответ генерируется…")
                                    .small()
                                    .color(s.text_muted.into_color32()),
                            );
                        }
                    });
                });
                if !state.streaming && !state.settings.providers.iter().any(|p| p.enabled) {
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new("Подключите модель в разделе «Провайдеры»")
                            .small()
                            .color(s.text_secondary.into_color32()),
                    );
                }
            });
    }

    pub fn ui(
        &mut self,
        ui: &mut egui::Ui,
        state: &mut AppState,
        settings: &AppSettings,
        icons: &IconSet,
    ) {
        self.check_stream(state, ui.ctx());
        let s = &settings.style;
        let width = ui.available_width().min(s.max_content_width).max(480.0);
        let height = ui.available_height();
        ui.allocate_ui_with_layout(
            egui::vec2(width, height),
            egui::Layout::top_down(egui::Align::Center),
            |content| {
                egui::ScrollArea::vertical()
                    .stick_to_bottom(true)
                    .auto_shrink([false; 2])
                    .show(content, |ui| {
                        ui.set_width(width);
                        ui.add_space(28.0);
                        for message in &state.messages {
                            self.message_ui(ui, message, settings, icons);
                            ui.add_space(18.0);
                        }
                        if state.streaming
                            && state.messages.last().map(|m| m.role.as_str()) != Some("assistant")
                        {
                            ui.horizontal(|ui| {
                                icons.label(ui, "spark", 16.0, s.accent.into_color32());
                                ui.label(
                                    egui::RichText::new("Думаю…")
                                        .color(s.text_muted.into_color32()),
                                );
                            });
                        }
                        if let Some(error) = &state.last_error {
                            egui::Frame::none()
                                .fill(s.error.into_color32().gamma_multiply(0.22))
                                .rounding(8.0)
                                .stroke(egui::Stroke::new(
                                    1.0_f32,
                                    s.error.into_color32().gamma_multiply(0.55),
                                ))
                                .inner_margin(egui::Margin::same(10.0))
                                .show(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new(error).color(s.error.into_color32()),
                                    );
                                });
                        }
                        ui.add_space(30.0);
                    });
                content.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                    ui.add_space(10.0);
                    self.composer(ui, state, settings, icons);
                    ui.add_space(8.0);
                    ui.horizontal_centered(|ui| {
                        ui.label(
                            egui::RichText::new("Z")
                                .strong()
                                .color(s.text_secondary.into_color32()),
                        );
                        ui.label(
                            egui::RichText::new("ZeroCode")
                                .small()
                                .color(s.text_secondary.into_color32()),
                        );
                        ui.label(
                            egui::RichText::new("·")
                                .small()
                                .color(s.text_muted.into_color32()),
                        );
                        ui.label(
                            egui::RichText::new("Rust · egui")
                                .small()
                                .color(s.text_muted.into_color32()),
                        );
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new("Enter — отправить")
                                .small()
                                .color(s.text_secondary.into_color32()),
                        );
                    });
                    ui.add_space(8.0);
                });
            },
        );
    }

    fn message_ui(
        &self,
        ui: &mut egui::Ui,
        message: &ChatMessage,
        settings: &AppSettings,
        icons: &IconSet,
    ) {
        let s = &settings.style;
        let content_width = ui.available_width().min(s.max_content_width);
        ui.allocate_ui_with_layout(
            egui::vec2(content_width, 0.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                if message.role == "user" {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                        egui::Frame::none()
                            .fill(s.element_bg.into_color32())
                            .stroke(egui::Stroke::new(1.0_f32, s.border_subtle.into_color32()))
                            .rounding(12.0)
                            .inner_margin(egui::Margin::symmetric(14.0, 10.0))
                            .show(ui, |ui| {
                                ui.set_max_width(content_width * 0.82);
                                ui.label(
                                    egui::RichText::new(&message.content)
                                        .color(s.text_main.into_color32()),
                                );
                            });
                    });
                } else {
                    ui.horizontal(|ui| {
                        egui::Frame::none()
                            .fill(s.accent.into_color32().gamma_multiply(0.22))
                            .rounding(10.0)
                            .inner_margin(egui::Margin::same(7.0))
                            .show(ui, |ui| {
                                icons.label(ui, "spark", 16.0, s.accent.into_color32());
                            });
                        ui.vertical(|ui| {
                            ui.label(
                                egui::RichText::new("ZeroCode")
                                    .small()
                                    .strong()
                                    .color(s.text_secondary.into_color32()),
                            );
                            ui.add_space(4.0);
                            ui.label(
                                egui::RichText::new(&message.content)
                                    .color(s.text_main.into_color32()),
                            );
                        });
                    });
                }
            },
        );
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
