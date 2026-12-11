use crate::app_state::AppState;
use crate::chat_view::ChatView;
use crate::icons::IconSet;
use crate::settings::AppSettings;
use crate::style::{apply_opencode_style, BG, BORDER_SUBTLE};
use eframe::egui;
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Page {
    #[default]
    Home,
    Search,
    Automations,
    Settings,
}

pub struct ZeroCodeApp {
    state: AppState,
    chat: ChatView,
    page: Page,
    maximized: bool,
    sidebar_open: bool,
    right_panel_open: bool,
    settings_section: usize,
    icons: Option<IconSet>,
    extra_chats: Vec<Arc<Mutex<ChatPane>>>,
    next_chat_id: u64,
    pending_close_ids: Arc<Mutex<Vec<u64>>>,
    accent_hex: String,
}

struct ChatPane {
    id: u64,
    title: String,
    state: AppState,
    view: ChatView,
    floating: bool,
    separate: bool,
}

impl Default for ZeroCodeApp {
    fn default() -> Self {
        let mut state = AppState::new();
        state.init_stream_channels();
        let accent_hex = format!(
            "#{:02X}{:02X}{:02X}",
            state.settings.style.accent.r,
            state.settings.style.accent.g,
            state.settings.style.accent.b
        );
        Self {
            state,
            chat: ChatView::default(),
            page: Page::Home,
            maximized: false,
            sidebar_open: true,
            right_panel_open: true,
            settings_section: 0,
            icons: None,
            extra_chats: Vec::new(),
            next_chat_id: 1,
            pending_close_ids: Arc::new(Mutex::new(Vec::new())),
            accent_hex,
        }
    }
}

impl ZeroCodeApp {
    fn topbar(&mut self, ctx: &egui::Context, settings: &AppSettings, icons: &IconSet) {
        let height = settings.style.top_panel_height.max(36.0);
        egui::TopBottomPanel::top("titlebar")
            .exact_height(height)
            .frame(
                egui::Frame::none()
                    .fill(settings.style.panel_bg.into_color32())
                    .inner_margin(egui::Margin::symmetric(12.0, 0.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let (menu_rect, menu_response) =
                        ui.allocate_exact_size(egui::vec2(28.0, 28.0), egui::Sense::click());
                    if menu_response.hovered() {
                        ui.painter()
                            .rect_filled(menu_rect, 5.0, egui::Color32::from_gray(42));
                    }
                    icons.paint(
                        ui,
                        "menu",
                        menu_rect.shrink(5.0),
                        settings.style.text_secondary.into_color32(),
                    );
                    if menu_response
                        .on_hover_text("Показать или скрыть боковую панель")
                        .clicked()
                    {
                        self.sidebar_open = !self.sidebar_open;
                    }
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new("ZeroCode")
                            .strong()
                            .color(settings.style.text_main),
                    );
                    ui.label(
                        egui::RichText::new("/  локальный проект")
                            .small()
                            .color(settings.style.text_muted),
                    );
                    let drag = ui.allocate_response(
                        egui::vec2((ui.available_width() - 200.0).max(0.0), height),
                        egui::Sense::click_and_drag(),
                    );
                    if drag.drag_started() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }
                    let (panel_rect, panel_response) =
                        ui.allocate_exact_size(egui::vec2(28.0, 28.0), egui::Sense::click());
                    if panel_response.hovered() {
                        ui.painter()
                            .rect_filled(panel_rect, 5.0, egui::Color32::from_gray(42));
                    }
                    icons.paint(
                        ui,
                        "panel",
                        egui::Rect::from_center_size(panel_rect.center(), egui::vec2(18.0, 18.0)),
                        if self.right_panel_open {
                            settings.style.accent.into_color32()
                        } else {
                            settings.style.text_secondary.into_color32()
                        },
                    );
                    if panel_response
                        .on_hover_text("Показать или скрыть правую панель")
                        .clicked()
                    {
                        self.right_panel_open = !self.right_panel_open;
                    }
                    if Self::window_control(
                        ui,
                        "minimize",
                        settings.style.text_secondary.into_color32(),
                        icons,
                    )
                    .clicked()
                    {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                    }
                    if Self::window_control(
                        ui,
                        if self.maximized {
                            "restore"
                        } else {
                            "maximize"
                        },
                        settings.style.text_secondary.into_color32(),
                        icons,
                    )
                    .clicked()
                    {
                        self.maximized = !self.maximized;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(self.maximized));
                    }
                    if Self::window_control(
                        ui,
                        "close",
                        settings.style.text_secondary.into_color32(),
                        icons,
                    )
                    .clicked()
                    {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
            });
    }

    fn sidebar(&mut self, ctx: &egui::Context, settings: &AppSettings, icons: &IconSet) {
        if !self.sidebar_open {
            return;
        }
        egui::SidePanel::left("sidebar")
            .exact_width(settings.style.sidebar_width.max(220.0))
            .resizable(false)
            .frame(
                egui::Frame::none()
                    .fill(settings.style.panel_bg.into_color32())
                    .inner_margin(egui::Margin::symmetric(12.0, 16.0))
                    .stroke(egui::Stroke::new(1.0_f32, BORDER_SUBTLE)),
            )
            .show(ctx, |ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        egui::Frame::none()
                            .fill(settings.style.accent.into_color32())
                            .rounding(8.0)
                            .inner_margin(egui::Margin::symmetric(8.0, 5.0))
                            .show(ui, |ui| {
                                ui.set_max_width(30.0);
                                ui.label(
                                    egui::RichText::new("Z")
                                        .strong()
                                        .color(settings.style.background.into_color32()),
                                );
                            });
                        ui.add_space(4.0);
                        ui.label(
                            egui::RichText::new("ZeroCode")
                                .size(16.0)
                                .strong()
                                .color(settings.style.text_main),
                        );
                    });
                    ui.add_space(24.0);

                    self.nav_button(ui, "Главная", "home", Page::Home, settings, icons);
                    self.nav_button(ui, "Поиск сессий", "search", Page::Search, settings, icons);
                    self.nav_button(
                        ui,
                        "Автоматизации",
                        "automations",
                        Page::Automations,
                        settings,
                        icons,
                    );
                    if ui
                        .add_sized(
                            [ui.available_width(), 36.0],
                            egui::Button::image_and_text(
                                icons.image("plus", 16.0, settings.style.text_main.into_color32()),
                                egui::RichText::new("Новая сессия").color(settings.style.text_main),
                            )
                            .fill(settings.style.background.into_color32())
                            .stroke(egui::Stroke::new(1.0_f32, BORDER_SUBTLE)),
                        )
                        .clicked()
                    {
                        self.page = Page::Home;
                        self.state.clear_chat();
                        self.state.last_error = None;
                    }

                    ui.add_space(24.0);
                    Self::section_label(ui, "ЧЕРНОВИКИ", settings);
                    ui.add_space(8.0);
                    egui::Frame::none()
                        .fill(settings.style.element_bg.into_color32())
                        .rounding(8.0)
                        .inner_margin(egui::Margin::same(10.0))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                icons.label(ui, "chat", 18.0, settings.style.accent.into_color32());
                                ui.vertical(|ui| {
                                    ui.label(
                                        egui::RichText::new(
                                            self.state
                                                .messages
                                                .first()
                                                .map(|m| {
                                                    m.content.chars().take(24).collect::<String>()
                                                })
                                                .filter(|s| !s.is_empty())
                                                .unwrap_or_else(|| "Новая сессия".into()),
                                        )
                                        .color(settings.style.text_main)
                                        .strong(),
                                    );
                                    ui.label(
                                        egui::RichText::new("сейчас · ZeroCode")
                                            .small()
                                            .color(settings.style.text_muted),
                                    );
                                });
                            });
                        });

                    ui.add_space(24.0);
                    Self::section_label(ui, "НЕДАВНИЕ", settings);
                    ui.add_space(8.0);
                    for (icon, title, project, time) in [
                        ("code", "Форк Opencode на Rust", "ZeroCode", "сейчас"),
                        ("automations", "Проверка автоматизации", "CheckVirus", "1 ч"),
                        ("cpu", "Декомпиляция проекта", "RustCopilot", "вчера"),
                    ] {
                        ui.horizontal(|ui| {
                            let (icon_rect, _) = ui
                                .allocate_exact_size(egui::vec2(28.0, 28.0), egui::Sense::hover());
                            ui.painter().rect_filled(
                                icon_rect,
                                7.0,
                                settings.style.element_bg.into_color32(),
                            );
                            icons.paint(
                                ui,
                                icon,
                                icon_rect.shrink(6.0),
                                settings.style.text_secondary.into_color32(),
                            );
                            ui.vertical(|ui| {
                                ui.label(
                                    egui::RichText::new(title)
                                        .small()
                                        .color(settings.style.text_secondary),
                                );
                                ui.label(
                                    egui::RichText::new(format!("{} · {}", project, time))
                                        .small()
                                        .color(settings.style.text_muted),
                                );
                            });
                        });
                        ui.add_space(7.0);
                    }

                    ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                        self.nav_button(
                            ui,
                            "Настройки",
                            "settings",
                            Page::Settings,
                            settings,
                            icons,
                        );
                        ui.add_space(8.0);
                        ui.separator();
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            let (avatar_rect, _) = ui
                                .allocate_exact_size(egui::vec2(34.0, 34.0), egui::Sense::hover());
                            ui.painter().circle_filled(
                                avatar_rect.center(),
                                17.0,
                                settings.style.accent.into_color32().gamma_multiply(0.25),
                            );
                            ui.painter().text(
                                avatar_rect.center(),
                                egui::Align2::CENTER_CENTER,
                                "U",
                                egui::FontId::proportional(13.0),
                                settings.style.accent.into_color32(),
                            );
                            ui.vertical(|ui| {
                                ui.label(
                                    egui::RichText::new("Локальный профиль")
                                        .small()
                                        .strong()
                                        .color(settings.style.text_main),
                                );
                                ui.label(
                                    egui::RichText::new("Настройки на этом устройстве")
                                        .small()
                                        .color(settings.style.text_muted),
                                );
                            });
                        });
                    });
                });
            });
    }

    fn right_panel(&mut self, ctx: &egui::Context, settings: &AppSettings, icons: &IconSet) {
        const PANEL_WIDTH: f32 = 304.0;
        let progress = ctx.animate_bool_with_time(
            egui::Id::new("zerocode_right_panel"),
            self.right_panel_open,
            0.22,
        );
        if progress <= 0.001 {
            return;
        }
        if progress < 0.999 {
            ctx.request_repaint();
        }

        let accent = settings.style.accent.into_color32();
        let text = settings.style.text_main.into_color32();
        let secondary = settings.style.text_secondary.into_color32();
        let muted = settings.style.text_muted.into_color32();

        let provider = self.state.get_active_provider().cloned();
        let build_mode = self.state.build_mode.clone();
        let effort_mode = self.state.effort_mode.clone();
        let session_title = self
            .state
            .messages
            .first()
            .map(|m| m.content.chars().take(64).collect::<String>())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Новая сессия".into());
        let current_dir = std::env::current_dir().ok();
        let project_name = current_dir
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "локальный проект".into());
        let project_path = current_dir
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_default();

        egui::SidePanel::right("right_panel")
            .exact_width((PANEL_WIDTH * progress).max(1.0))
            .resizable(false)
            .frame(
                egui::Frame::none()
                    .fill(settings.style.panel_bg.into_color32())
                    .stroke(egui::Stroke::new(1.0_f32, BORDER_SUBTLE))
                    .inner_margin(egui::Margin::symmetric(16.0, 16.0)),
            )
            .show(ctx, |ui| {
                ui.set_clip_rect(ui.clip_rect());
                ui.set_width(PANEL_WIDTH - 32.0);
                ui.set_opacity(progress);

                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("Сессия")
                            .size(16.0)
                            .strong()
                            .color(text),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if icons
                            .button(ui, "close", 14.0, secondary)
                            .on_hover_text("Скрыть правую панель")
                            .clicked()
                        {
                            self.right_panel_open = false;
                        }
                    });
                });
                ui.add_space(14.0);

                egui::Frame::none()
                    .fill(settings.style.element_bg.into_color32())
                    .rounding(10.0)
                    .inner_margin(egui::Margin::same(12.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (mark_rect, _) = ui
                                .allocate_exact_size(egui::vec2(34.0, 34.0), egui::Sense::hover());
                            ui.painter().rect_filled(
                                mark_rect,
                                10.0,
                                settings.style.accent.into_color32().gamma_multiply(0.22),
                            );
                            ui.painter().text(
                                mark_rect.center(),
                                egui::Align2::CENTER_CENTER,
                                "Z",
                                egui::FontId::proportional(15.0),
                                accent,
                            );
                            ui.vertical(|ui| {
                                ui.label(
                                    egui::RichText::new(session_title)
                                        .small()
                                        .strong()
                                        .color(text),
                                );
                                ui.label(
                                    egui::RichText::new("ZeroCode · сейчас")
                                        .small()
                                        .color(muted),
                                );
                            });
                        });
                    });

                ui.add_space(20.0);
                Self::section_label(ui, "МОДЕЛЬ", settings);
                ui.add_space(8.0);
                match &provider {
                    Some(p) => {
                        let model = if p.model.is_empty() {
                            "Модель не выбрана"
                        } else {
                            p.model.as_str()
                        };
                        ui.label(egui::RichText::new(model).color(text));
                        let name = if p.name.is_empty() {
                            "Провайдер"
                        } else {
                            p.name.as_str()
                        };
                        ui.label(egui::RichText::new(name).small().color(muted));
                    }
                    None => {
                        ui.label(
                            egui::RichText::new("Модель не подключена")
                                .small()
                                .color(secondary),
                        );
                        ui.add_space(2.0);
                        if ui.small_button("Открыть настройки").clicked() {
                            self.page = Page::Settings;
                        }
                    }
                }

                ui.add_space(20.0);
                Self::section_label(ui, "ПРОЕКТ", settings);
                ui.add_space(8.0);
                ui.label(egui::RichText::new(project_name).color(text));
                if !project_path.is_empty() {
                    ui.label(egui::RichText::new(project_path).small().color(muted));
                }

                ui.add_space(20.0);
                Self::section_label(ui, "ПАРАМЕТРЫ", settings);
                ui.add_space(8.0);
                for (label, value) in [("Режим", build_mode), ("Усилие", effort_mode)] {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(label).small().color(muted));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(egui::RichText::new(value).small().color(secondary));
                        });
                    });
                    ui.add_space(4.0);
                }

                ui.add_space(20.0);
                ui.label(
                    egui::RichText::new("Панель скрывается кнопкой в правом верхнем углу.")
                        .small()
                        .color(muted),
                );
            });
    }

    fn nav_button(
        &mut self,
        ui: &mut egui::Ui,
        label: &str,
        icon: &str,
        page: Page,
        settings: &AppSettings,
        icons: &IconSet,
    ) {
        let selected = self.page == page;
        let color = if selected {
            settings.style.text_main.into_color32()
        } else {
            settings.style.text_secondary.into_color32()
        };
        let fill = if selected {
            settings.style.accent.into_color32().gamma_multiply(0.12)
        } else {
            egui::Color32::TRANSPARENT
        };
        if ui
            .add_sized(
                [ui.available_width(), 36.0],
                egui::Button::image_and_text(
                    icons.image(icon, 17.0, color),
                    egui::RichText::new(label).color(color),
                )
                .fill(fill),
            )
            .clicked()
        {
            self.page = page;
            self.state.active_sidebar_item = label.to_string();
        }
        ui.add_space(3.0);
    }

    fn section_label(ui: &mut egui::Ui, label: &str, settings: &AppSettings) {
        ui.label(
            egui::RichText::new(label)
                .size(10.0)
                .strong()
                .color(settings.style.text_muted),
        );
    }

    fn window_control(
        ui: &mut egui::Ui,
        kind: &str,
        color: egui::Color32,
        icons: &IconSet,
    ) -> egui::Response {
        let (rect, response) = ui.allocate_exact_size(egui::vec2(38.0, 28.0), egui::Sense::click());
        if response.hovered() {
            ui.painter()
                .rect_filled(rect, 5.0, egui::Color32::from_gray(43));
        }
        let icon = match kind {
            "minimize" => "minimize",
            "maximize" => "maximize",
            "restore" => "restore",
            _ => "close",
        };
        icons.paint(
            ui,
            icon,
            egui::Rect::from_center_size(rect.center(), egui::vec2(15.0, 15.0)),
            color,
        );
        response
    }

    fn home(&mut self, ui: &mut egui::Ui, settings: &AppSettings, icons: &IconSet) {
        let width = ui
            .available_width()
            .min(settings.style.max_content_width)
            .max(520.0);
        ui.vertical_centered(|ui| {
            ui.add_space((ui.available_height() * 0.13).clamp(40.0, 130.0));
            let (mark_rect, _) =
                ui.allocate_exact_size(egui::vec2(52.0, 52.0), egui::Sense::hover());
            ui.painter().rect_filled(
                mark_rect,
                16.0,
                settings.style.accent.into_color32().gamma_multiply(0.22),
            );
            ui.painter().text(
                mark_rect.center(),
                egui::Align2::CENTER_CENTER,
                "Z",
                egui::FontId::proportional(22.0),
                settings.style.accent.into_color32(),
            );
            ui.add_space(20.0);
            ui.label(
                egui::RichText::new("Что будем создавать?")
                    .size(30.0)
                    .strong()
                    .color(settings.style.text_main),
            );
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new(
                    "Опишите задачу — ZeroCode поможет разобраться и написать код.",
                )
                .size(14.0)
                .color(settings.style.text_secondary),
            );
            ui.add_space(28.0);
            ui.allocate_ui_with_layout(
                egui::vec2(width, ui.available_height().min(180.0)),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    self.chat.composer(ui, &mut self.state, settings, icons);
                },
            );
            ui.add_space(16.0);
            let suggestions = [
                "Объясни код в проекте",
                "Найди и исправь ошибку",
                "Добавь новую функцию",
            ];
            // Ширина ряда подсказок фиксирована: parent-центрирование учитывает
            // именно размер выделенного блока, а не фактическую ширину кнопок.
            let row_width = 438.0;
            ui.allocate_ui_with_layout(
                egui::vec2(row_width, 36.0),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    for suggestion in suggestions {
                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new(suggestion)
                                        .small()
                                        .color(settings.style.text_secondary),
                                )
                                .fill(settings.style.background.into_color32())
                                .stroke(egui::Stroke::new(1.0_f32, BORDER_SUBTLE)),
                            )
                            .clicked()
                        {
                            self.state.input_text = suggestion.to_string();
                        }
                    }
                },
            );
        });
    }

    fn settings_page(
        ui: &mut egui::Ui,
        settings: &mut AppSettings,
        section: &mut usize,
        saved: &mut bool,
        icons: &IconSet,
        accent_hex: &mut String,
    ) {
        let text = settings.style.text_main.into_color32();
        let muted = settings.style.text_muted.into_color32();
        let accent = settings.style.accent.into_color32();
        let content_width = ui.available_width().min(820.0);
        let available_height = ui.available_height();
        ui.vertical_centered(|ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(content_width, available_height),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
            ui.spacing_mut().text_edit_width = 340.0;
            ui.add_space(28.0);
            ui.label(egui::RichText::new("Настройки").size(28.0).strong().color(text));
            ui.label(egui::RichText::new("Настройте внешний вид и подключение моделей.").color(muted));
            ui.add_space(24.0);
            ui.horizontal(|ui| {
                for (i, label) in ["Основные", "Внешний вид", "Провайдеры"].iter().enumerate() {
                    if ui.selectable_label(*section == i, *label).clicked() { *section = i; }
                    ui.add_space(4.0);
                }
            });
            ui.add_space(16.0);
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                match *section {
                    0 => {
                        Self::settings_heading(ui, "Основные", "Язык и поведение приложения", text, muted);
                        Self::field_label(ui, "Язык", muted);
                        egui::ComboBox::from_id_salt("settings_language").selected_text(&settings.language).show_ui(ui, |ui| {
                            ui.selectable_value(&mut settings.language, "Русский".into(), "Русский");
                            ui.selectable_value(&mut settings.language, "English".into(), "English");
                        });
                        ui.add_space(18.0);
                        Self::field_label(ui, "Среда по умолчанию", muted);
                        ui.text_edit_singleline(&mut settings.default_environment);
                        ui.add_space(18.0);
                        ui.checkbox(&mut settings.auto_accept_decisions, "Автоматически принимать решения");
                        ui.checkbox(&mut settings.agent_in_editor, "Показывать выбор агента в редакторе");
                        ui.checkbox(&mut settings.keep_side_panel, "Сохранять боковую панель между сессиями");
                        ui.checkbox(&mut settings.spell_check, "Проверка орфографии");
                    }
                    1 => {
                        Self::settings_heading(ui, "Внешний вид", "Настройте цветовую схему и плотность интерфейса", text, muted);
                        ui.label(egui::RichText::new("ТЕМА").size(10.0).strong().color(muted));
                        ui.add_space(8.0);
                        ui.horizontal_wrapped(|ui| {
                            for (id, title, color) in [
                                ("graphite", "Графит", egui::Color32::from_rgb(36, 36, 36)),
                                ("paper", "Бумага", egui::Color32::from_rgb(239, 236, 227)),
                                ("midnight", "Полночь", egui::Color32::from_rgb(27, 37, 58)),
                                ("forest", "Лес", egui::Color32::from_rgb(31, 45, 37)),
                                ("rose", "Роза", egui::Color32::from_rgb(51, 37, 43)),
                                ("sand", "Песок", egui::Color32::from_rgb(49, 41, 31)),
                                ("violet", "Фиолет", egui::Color32::from_rgb(39, 32, 49)),
                                ("ocean", "Океан", egui::Color32::from_rgb(27, 42, 48)),
                            ] {
                                let selected = settings.appearance == id;
                                let accent = settings.style.accent.into_color32();
                                let card_size = egui::vec2(152.0, 64.0);
                                let (card, response) =
                                    ui.allocate_exact_size(card_size, egui::Sense::click());
                                let hovered = response.hovered();
                                let response = if hovered {
                                    response.on_hover_cursor(egui::CursorIcon::PointingHand)
                                } else {
                                    response
                                };
                                let fill = if selected {
                                    accent.gamma_multiply(0.14)
                                } else if hovered {
                                    settings.style.element_bg.into_color32()
                                } else {
                                    settings.style.panel_bg.into_color32()
                                };
                                let stroke_color = if selected {
                                    accent
                                } else {
                                    settings.style.border_subtle.into_color32()
                                };
                                ui.painter().rect_filled(
                                    card,
                                    settings.style.radius,
                                    fill,
                                );
                                ui.painter().rect_stroke(
                                    card,
                                    settings.style.radius,
                                    egui::Stroke::new(if selected { 1.5_f32 } else { 1.0_f32 }, stroke_color),
                                );
                                let swatch = egui::Rect::from_min_size(
                                    card.min + egui::vec2(10.0, 11.0),
                                    egui::vec2(64.0, 42.0),
                                );
                                ui.painter().rect_filled(swatch, 7.0, color);
                                ui.painter().rect_filled(
                                    egui::Rect::from_min_size(
                                        swatch.min + egui::vec2(7.0, 8.0),
                                        egui::vec2(18.0, 26.0),
                                    ),
                                    4.0,
                                    color.gamma_multiply(0.65),
                                );
                                ui.painter().rect_filled(
                                    egui::Rect::from_min_size(
                                        swatch.min + egui::vec2(30.0, 10.0),
                                        egui::vec2(24.0, 6.0),
                                    ),
                                    3.0,
                                    egui::Color32::from_white_alpha(160),
                                );
                                ui.painter().rect_filled(
                                    egui::Rect::from_min_size(
                                        swatch.min + egui::vec2(30.0, 22.0),
                                        egui::vec2(18.0, 4.0),
                                    ),
                                    2.0,
                                    egui::Color32::from_white_alpha(90),
                                );
                                let label_x = if selected { swatch.right() + 22.0 } else { swatch.right() + 8.0 };
                                let label_pos = egui::pos2(label_x, card.center().y);
                                if selected {
                                    icons.paint(
                                        ui,
                                        "check-circle",
                                        egui::Rect::from_center_size(
                                            egui::pos2(swatch.right() + 12.0, card.center().y),
                                            egui::vec2(15.0, 15.0),
                                        ),
                                        accent,
                                    );
                                }
                                ui.painter().text(
                                    label_pos,
                                    egui::Align2::LEFT_CENTER,
                                    title,
                                    egui::FontId::proportional(12.0),
                                    if selected { text } else { settings.style.text_secondary.into_color32() },
                                );
                                if response.clicked() {
                                    settings.appearance = id.to_string();
                                    settings.style.apply_appearance(id);
                                    *accent_hex = format!("#{:02X}{:02X}{:02X}", settings.style.accent.r, settings.style.accent.g, settings.style.accent.b);
                                    settings.theme = if id == "paper" { "light" } else { "dark" }.to_string();
                                }
                            }
                        });
                        ui.add_space(22.0);
                        ui.label(egui::RichText::new("ТОЧНАЯ НАСТРОЙКА").size(10.0).strong().color(muted));
                        ui.add_space(8.0);
                        ui.horizontal(|ui| { icons.label(ui, "palette", 16.0, settings.style.accent.into_color32()); ui.label(egui::RichText::new("Цвет акцента").color(text)); });
                        ui.horizontal(|ui| {
                            for swatch in [
                                egui::Color32::from_rgb(227,164,125), egui::Color32::from_rgb(130,158,235),
                                egui::Color32::from_rgb(134,189,145), egui::Color32::from_rgb(224,144,169),
                                egui::Color32::from_rgb(194,168,232), egui::Color32::from_rgb(225,191,103),
                            ] {
                                let (rect, response) = ui.allocate_exact_size(egui::vec2(28.0, 28.0), egui::Sense::click());
                                ui.painter().circle_filled(rect.center(), 9.0, swatch);
                                if response.clicked() { settings.style.accent = crate::settings::RgbaColor::from_color32(swatch); settings.style.primary = settings.style.accent; }
                            }
                            ui.add_space(8.0);
                            let mut accent = settings.style.accent.into_color32();
                            if egui::color_picker::color_edit_button_srgba(ui, &mut accent, egui::color_picker::Alpha::Opaque).changed() {
                                settings.style.accent = crate::settings::RgbaColor::from_color32(accent);
                                settings.style.primary = settings.style.accent;
                            }
                        });
                        ui.add_space(8.0);
                        ui.label(egui::RichText::new("ПОВЕРХНОСТИ И ТЕКСТ").size(10.0).strong().color(muted));
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(egui::RichText::new("Фон").small().color(muted));
                                let mut color = settings.style.background.into_color32();
                                if egui::color_picker::color_edit_button_srgba(ui, &mut color, egui::color_picker::Alpha::Opaque).changed() { settings.style.background = crate::settings::RgbaColor::from_color32(color); }
                            });
                            ui.vertical(|ui| {
                                ui.label(egui::RichText::new("Панели").small().color(muted));
                                let mut color = settings.style.panel_bg.into_color32();
                                if egui::color_picker::color_edit_button_srgba(ui, &mut color, egui::color_picker::Alpha::Opaque).changed() { settings.style.panel_bg = crate::settings::RgbaColor::from_color32(color); }
                            });
                            ui.vertical(|ui| {
                                ui.label(egui::RichText::new("Элементы").small().color(muted));
                                let mut color = settings.style.element_bg.into_color32();
                                if egui::color_picker::color_edit_button_srgba(ui, &mut color, egui::color_picker::Alpha::Opaque).changed() { settings.style.element_bg = crate::settings::RgbaColor::from_color32(color); }
                            });
                            ui.vertical(|ui| {
                                ui.label(egui::RichText::new("Текст").small().color(muted));
                                let mut color = settings.style.text_main.into_color32();
                                if egui::color_picker::color_edit_button_srgba(ui, &mut color, egui::color_picker::Alpha::Opaque).changed() { settings.style.text_main = crate::settings::RgbaColor::from_color32(color); }
                            });
                            ui.vertical(|ui| {
                                ui.label(egui::RichText::new("Вторичный").small().color(muted));
                                let mut color = settings.style.text_secondary.into_color32();
                                if egui::color_picker::color_edit_button_srgba(ui, &mut color, egui::color_picker::Alpha::Opaque).changed() { settings.style.text_secondary = crate::settings::RgbaColor::from_color32(color); }
                            });
                        });
                        ui.add_space(10.0);
                        Self::field_label(ui, "Цвет акцента (HEX)", muted);
                        if ui
                            .add(
                                egui::TextEdit::singleline(accent_hex)
                                    .desired_width(140.0)
                                    .char_limit(7)
                                    .text_color(settings.style.text_main.into_color32()),
                            )
                            .changed() {
                            let hex = accent_hex.trim().trim_start_matches('#');
                            if hex.len() == 6 {
                                if let Ok(value) = u32::from_str_radix(hex, 16) {
                                    let color = egui::Color32::from_rgb((value >> 16) as u8, (value >> 8) as u8, value as u8);
                                    settings.style.accent = crate::settings::RgbaColor::from_color32(color);
                                    settings.style.primary = settings.style.accent;
                                }
                            }
                        }
                        ui.add_space(12.0);
                        ui.add(egui::Slider::new(&mut settings.style.font_size_body, 12.0..=18.0).text("Размер текста"));
                        ui.add(egui::Slider::new(&mut settings.style.radius, 4.0..=16.0).text("Скругление углов"));
                        ui.add(egui::Slider::new(&mut settings.style.density, 0.75..=1.25).text("Плотность интерфейса"));
                        ui.add(egui::Slider::new(&mut settings.style.sidebar_width, 220.0..=360.0).text("Ширина боковой панели"));
                        ui.add_space(16.0);
                        Self::settings_heading(ui, "Рабочее пространство", "Показывайте несколько независимых сессий одновременно", text, muted);
                        ui.horizontal(|ui| {
                            icons.label(ui, "columns", 18.0, settings.style.accent.into_color32());
                            ui.label(egui::RichText::new("Чаты в сетке").color(text));
                            for count in 1..=4 {
                                if ui.selectable_label(settings.split_count == count, format!("{count}")).clicked() { settings.split_count = count; }
                            }
                        });
                        ui.horizontal(|ui| {
                            icons.label(ui, "multi-window", 18.0, settings.style.accent.into_color32());
                            ui.label(egui::RichText::new("Мини-чаты поверх главного экрана").color(text));
                            if ui.small_button("−").clicked() { settings.floating_chat_count = settings.floating_chat_count.saturating_sub(1); }
                            ui.label(settings.floating_chat_count.to_string());
                            if ui.small_button("+").clicked() { settings.floating_chat_count = (settings.floating_chat_count + 1).min(3); }
                        });
                        ui.checkbox(&mut settings.scale_related_fields, "Масштабировать связанные поля");
                        Self::field_label(ui, "Поведение последующих сообщений", muted);
                        egui::ComboBox::from_id_salt("settings_subsequent").selected_text(&settings.subsequent_messages).show_ui(ui, |ui| {
                            ui.selectable_value(&mut settings.subsequent_messages, "Написать".into(), "Написать");
                            ui.selectable_value(&mut settings.subsequent_messages, "Завершить".into(), "Завершить");
                        });
                    }
                    _ => {
                        Self::settings_heading(ui, "Провайдеры моделей", "OpenAI-совместимые API и локальные серверы", text, muted);
                        for provider in &mut settings.providers {
                            let mut delete_provider = false;
                            egui::Frame::none().fill(settings.style.panel_bg.into_color32()).rounding(settings.style.radius).stroke(egui::Stroke::new(1.0_f32, BORDER_SUBTLE)).inner_margin(egui::Margin::same(14.0)).show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.label(egui::RichText::new(if provider.name.is_empty() { "Новый провайдер" } else { &provider.name }).strong().color(text));
                                        ui.label(egui::RichText::new(&provider.base_url).small().color(muted));
                                    });
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| { ui.checkbox(&mut provider.enabled, "Включён"); });
                                });
                                ui.add_space(10.0);
                                ui.columns(2, |cols| {
                                    cols[0].label("Название"); cols[0].text_edit_singleline(&mut provider.name);
                                    cols[1].label("Модель"); cols[1].text_edit_singleline(&mut provider.model);
                                });
                                ui.add_space(8.0);
                                ui.label("Базовый URL"); ui.text_edit_singleline(&mut provider.base_url);
                                ui.add_space(8.0);
                                ui.label("API-ключ"); ui.add(egui::TextEdit::singleline(&mut provider.api_key).password(true));
                                ui.add_space(8.0);
                                ui.horizontal(|ui| {
                                    if ui.small_button("Использовать").clicked() { settings.selected_provider = Some(provider.name.clone()); settings.selected_model = provider.model.clone(); }
                                    if ui.small_button("Удалить").clicked() { delete_provider = true; }
                                });
                            });
                            if delete_provider { provider.name = "__DELETE__".into(); }
                            ui.add_space(10.0);
                        }
                        settings.providers.retain(|p| p.name != "__DELETE__");
                        if ui.button("＋  Добавить провайдера").clicked() { settings.providers.push(Default::default()); }
                        if settings.providers.is_empty() {
                            ui.label(egui::RichText::new("Пока нет подключённых провайдеров. Добавьте API, чтобы начать общаться с моделью.").color(muted));
                        }
                    }
                }
                ui.add_space(24.0);
                if ui.add(egui::Button::image_and_text(icons.image("save", 16.0, settings.style.background.into_color32()), egui::RichText::new("Сохранить настройки").color(settings.style.background.into_color32())).fill(accent)).clicked() {
                    settings.save();
                    *saved = true;
                }
                });
                },
            );
        });
    }

    fn settings_heading(
        ui: &mut egui::Ui,
        title: &str,
        subtitle: &str,
        text: egui::Color32,
        muted: egui::Color32,
    ) {
        ui.label(egui::RichText::new(title).size(18.0).strong().color(text));
        ui.label(egui::RichText::new(subtitle).small().color(muted));
        ui.add_space(18.0);
    }

    fn field_label(ui: &mut egui::Ui, text: &str, muted: egui::Color32) {
        ui.label(egui::RichText::new(text).small().color(muted));
        ui.add_space(4.0);
    }

    fn placeholder_page(
        ui: &mut egui::Ui,
        title: &str,
        subtitle: &str,
        settings: &AppSettings,
        icons: &IconSet,
    ) {
        ui.vertical_centered(|ui| {
            ui.add_space(110.0);
            ui.horizontal_centered(|ui| {
                icons.label(ui, "info", 30.0, settings.style.accent.into_color32())
            });
            ui.add_space(12.0);
            ui.label(
                egui::RichText::new(title)
                    .size(24.0)
                    .strong()
                    .color(settings.style.text_main),
            );
            ui.add_space(8.0);
            ui.label(egui::RichText::new(subtitle).color(settings.style.text_secondary));
        });
    }

    fn add_chat(&mut self, settings: &AppSettings, floating: bool, separate: bool) {
        let id = self.next_chat_id;
        self.next_chat_id = self.next_chat_id.saturating_add(1);
        let mut state = AppState::new();
        state.settings = settings.clone();
        state.refresh_llm_client();
        state.init_stream_channels();
        state.current_session = Some(format!("Сессия {id}"));
        self.extra_chats.push(Arc::new(Mutex::new(ChatPane {
            id,
            title: format!("Сессия {id}"),
            state,
            view: ChatView::default(),
            floating,
            separate,
        })));
    }

    fn detach_main_chat(&mut self, settings: &AppSettings) {
        if self.state.streaming {
            self.state.last_error = Some(
                "Дождитесь завершения ответа, прежде чем перемещать сессию в отдельное окно."
                    .into(),
            );
            return;
        }
        if self.state.messages.is_empty() {
            self.add_chat(settings, false, true);
            return;
        }
        let id = self.next_chat_id;
        self.next_chat_id = self.next_chat_id.saturating_add(1);
        let mut state = AppState::new();
        state.settings = settings.clone();
        state.refresh_llm_client();
        state.init_stream_channels();
        state.current_session = Some(format!("Сессия {id}"));
        state.messages = std::mem::take(&mut self.state.messages);
        self.extra_chats.push(Arc::new(Mutex::new(ChatPane {
            id,
            title: "Главная сессия".into(),
            state,
            view: ChatView::default(),
            floating: false,
            separate: true,
        })));
    }

    fn workspace(
        &mut self,
        ui: &mut egui::Ui,
        settings: &AppSettings,
        icons: &IconSet,
        ctx: &egui::Context,
    ) {
        let visible_count = settings.split_count.clamp(1, 4);
        let panes = self.extra_chats.clone();
        let mut close_ids = Vec::new();
        let mut separate_ids = Vec::new();

        ui.horizontal(|ui| {
            icons.label(ui, "columns", 17.0, settings.style.accent.into_color32());
            ui.label(
                egui::RichText::new("Рабочее пространство")
                    .strong()
                    .color(settings.style.text_main.into_color32()),
            );
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new("Панелей")
                    .small()
                    .color(settings.style.text_muted.into_color32()),
            );
            for count in 1..=4 {
                if ui
                    .selectable_label(settings.split_count == count, count.to_string())
                    .clicked()
                {
                    self.state.settings.split_count = count;
                    self.state.settings.save();
                }
            }
            ui.separator();
            if icons
                .button(
                    ui,
                    "plus",
                    14.0,
                    settings.style.text_secondary.into_color32(),
                )
                .on_hover_text("Добавить сессию")
                .clicked()
            {
                self.add_chat(settings, false, false);
                let tiled = self
                    .extra_chats
                    .iter()
                    .filter(|pane| {
                        pane.try_lock()
                            .map(|pane| !pane.floating && !pane.separate)
                            .unwrap_or(false)
                    })
                    .count();
                self.state.settings.split_count = (tiled + 1).clamp(2, 4);
                self.state.settings.save();
            }
            if icons
                .button(
                    ui,
                    "multi-window",
                    14.0,
                    settings.style.text_secondary.into_color32(),
                )
                .on_hover_text("Создать мини-чат поверх экрана")
                .clicked()
            {
                self.add_chat(settings, true, false);
                self.state.settings.floating_chat_count = self
                    .state
                    .settings
                    .floating_chat_count
                    .saturating_add(1)
                    .min(3);
                self.state.settings.save();
            }
            if icons
                .button(
                    ui,
                    "window-tabs",
                    14.0,
                    settings.style.text_secondary.into_color32(),
                )
                .on_hover_text("Открыть новый чат в отдельном окне Windows")
                .clicked()
            {
                self.detach_main_chat(settings);
            }
        });
        ui.add_space(8.0);

        if visible_count == 1 && self.state.messages.is_empty() && panes.is_empty() {
            self.home(ui, settings, icons);
        } else if visible_count == 1 && self.state.messages.is_empty() {
            self.home(ui, settings, icons);
        } else {
            let body = ui.available_rect_before_wrap();
            let count = visible_count.max(1);
            let columns = if count == 1 { 1 } else { 2 };
            let gap = 12.0;
            let visible_panes: Vec<_> = panes
                .iter()
                .filter_map(|pane| {
                    pane.try_lock()
                        .ok()
                        .filter(|pane| !pane.floating && !pane.separate)
                        .map(|_| pane.clone())
                })
                .take(count.saturating_sub(1))
                .collect();
            let rows = count.div_ceil(columns);
            let cell_w = (body.width() - gap * (columns - 1) as f32) / columns as f32;
            let cell_h = (body.height() - gap * (rows - 1) as f32) / rows as f32;
            for index in 0..count {
                let cell_rect = egui::Rect::from_min_size(
                    body.min
                        + egui::vec2(
                            (index % columns) as f32 * (cell_w + gap),
                            (index / columns) as f32 * (cell_h + gap),
                        ),
                    egui::vec2(cell_w, cell_h),
                );
                if index > 0 && visible_panes.get(index - 1).is_none() {
                    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(cell_rect), |ui| {
                        egui::Frame::none()
                            .fill(settings.style.panel_bg.into_color32())
                            .stroke(egui::Stroke::new(
                                1.0_f32,
                                settings.style.border_subtle.into_color32(),
                            ))
                            .rounding(settings.style.radius)
                            .inner_margin(egui::Margin::same(14.0))
                            .show(ui, |ui| {
                                ui.set_min_size(cell_rect.size() - egui::vec2(28.0, 28.0));
                                ui.vertical_centered(|ui| {
                                    ui.add_space((ui.available_height() * 0.28).max(24.0));
                                    icons.label(
                                        ui,
                                        "chat",
                                        24.0,
                                        settings.style.text_muted.into_color32(),
                                    );
                                    ui.add_space(10.0);
                                    ui.label(
                                        egui::RichText::new("Пустая панель")
                                            .strong()
                                            .color(settings.style.text_secondary.into_color32()),
                                    );
                                    ui.add_space(6.0);
                                    if icons
                                        .button_with_text(
                                            ui,
                                            "plus",
                                            "Создать независимый чат",
                                            settings.style.text_main.into_color32(),
                                        )
                                        .clicked()
                                    {
                                        self.add_chat(settings, false, false);
                                    }
                                });
                            });
                    });
                    continue;
                }
                let (rect, state_ptr, title, pane_id) = if index == 0 {
                    (cell_rect, None, "Главная сессия".to_string(), 0)
                } else if let Some(pane) = visible_panes.get(index - 1) {
                    let guard = match pane.try_lock() {
                        Ok(guard) => guard,
                        Err(_) => continue,
                    };
                    let rect = cell_rect;
                    let id = guard.id;
                    let title = guard.title.clone();
                    drop(guard);
                    (rect, Some(pane.clone()), title, id)
                } else {
                    continue;
                };
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(rect), |ui| {
                    ui.set_clip_rect(rect.intersect(ui.clip_rect()));
                    ui.set_max_size(
                        (rect.size() - egui::vec2(20.0, 20.0)).max(egui::vec2(60.0, 60.0)),
                    );
                    egui::Frame::none()
                        .fill(settings.style.panel_bg.into_color32())
                        .stroke(egui::Stroke::new(
                            1.0_f32,
                            settings.style.border_subtle.into_color32(),
                        ))
                        .rounding(settings.style.radius)
                        .inner_margin(egui::Margin::same(10.0))
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.horizontal(|ui| {
                                icons.label(ui, "chat", 15.0, settings.style.accent.into_color32());
                                ui.label(
                                    egui::RichText::new(title)
                                        .strong()
                                        .color(settings.style.text_main.into_color32()),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if pane_id != 0 {
                                            if icons
                                                .button(
                                                    ui,
                                                    "close",
                                                    13.0,
                                                    settings.style.text_muted.into_color32(),
                                                )
                                                .clicked()
                                            {
                                                close_ids.push(pane_id);
                                            }
                                            if icons
                                                .button(
                                                    ui,
                                                    "window-tabs",
                                                    13.0,
                                                    settings.style.text_muted.into_color32(),
                                                )
                                                .on_hover_text("Открыть в отдельном окне")
                                                .clicked()
                                            {
                                                separate_ids.push(pane_id);
                                            }
                                        } else if ui
                                            .small_button("＋")
                                            .on_hover_text("Добавить сессию")
                                            .clicked()
                                        {
                                            self.add_chat(settings, false, false);
                                        }
                                    },
                                );
                            });
                            ui.separator();
                            if pane_id == 0 {
                                if self.state.messages.is_empty() && count == 1 {
                                    self.home(ui, settings, icons);
                                } else if self.state.messages.is_empty() {
                                    self.chat.compact_ui(ui, &mut self.state, settings, icons);
                                } else {
                                    self.chat.compact_ui(ui, &mut self.state, settings, icons);
                                }
                            } else if let Some(pane) = state_ptr {
                                if let Ok(mut pane) = pane.try_lock() {
                                    let ChatPane { state, view, .. } = &mut *pane;
                                    view.compact_ui(ui, state, settings, icons);
                                }
                            }
                        })
                });
            }
        }

        let close_sink = self.pending_close_ids.clone();
        for pane_handle in &panes {
            let Ok(mut pane) = pane_handle.try_lock() else {
                continue;
            };
            let id = pane.id;
            if pane.floating {
                let mut open = true;
                egui::Window::new(
                    egui::RichText::new(&pane.title)
                        .small()
                        .strong()
                        .color(settings.style.text_main.into_color32()),
                )
                .id(egui::Id::new(("floating-chat", id)))
                .open(&mut open)
                .resizable(true)
                .collapsible(false)
                .default_size(egui::vec2(360.0, 400.0))
                .default_pos(egui::pos2(
                    ui.max_rect().right() - 384.0 - ((id - 1) % 3) as f32 * 372.0,
                    ui.max_rect().top() + 64.0,
                ))
                .frame(
                    egui::Frame::none()
                        .fill(settings.style.panel_bg.into_color32())
                        .stroke(egui::Stroke::new(
                            1.0_f32,
                            settings.style.border_subtle.into_color32(),
                        ))
                        .rounding(settings.style.radius)
                        .inner_margin(egui::Margin::same(10.0))
                        .outer_margin(egui::Margin::same(6.0)),
                )
                .show(ctx, |ui| {
                    let ChatPane { state, view, .. } = &mut *pane;
                    view.ui(ui, state, settings, icons);
                });
                if !open {
                    close_ids.push(id);
                }
            }
            if pane.separate {
                let viewport_id = egui::ViewportId::from_hash_of(("zerocode-chat", id));
                let builder = egui::ViewportBuilder::default()
                    .with_title(format!("ZeroCode — {}", pane.title))
                    .with_inner_size([780.0, 680.0])
                    .with_min_inner_size([520.0, 420.0])
                    .with_position([160.0, 120.0]);
                let separate_handle = pane_handle.clone();
                let close_sink = close_sink.clone();
                let icons = icons.clone();
                let settings = settings.clone();
                let parent_ctx = ctx.clone();
                drop(pane);
                ctx.show_viewport_deferred(viewport_id, builder, move |viewport_ctx, _class| {
                    if viewport_ctx.input(|input| input.viewport().close_requested()) {
                        if let Ok(mut ids) = close_sink.lock() {
                            ids.push(id);
                        }
                        parent_ctx.request_repaint();
                        return;
                    }
                    if let Ok(mut pane) = separate_handle.try_lock() {
                        crate::style::apply_opencode_style(viewport_ctx, &settings.style);
                        egui::CentralPanel::default()
                            .frame(
                                egui::Frame::none().fill(settings.style.background.into_color32()),
                            )
                            .show(viewport_ctx, |ui| {
                                ui.horizontal(|ui| {
                                    icons.label(
                                        ui,
                                        "chat",
                                        15.0,
                                        settings.style.accent.into_color32(),
                                    );
                                    ui.heading(&pane.title);
                                });
                                ui.separator();
                                let ChatPane { state, view, .. } = &mut *pane;
                                view.ui(ui, state, &settings, &icons);
                            });
                    }
                });
            }
        }
        if let Ok(mut pending) = self.pending_close_ids.lock() {
            close_ids.append(&mut *pending);
        }
        for id in &close_ids {
            if let Some(pane) = self
                .extra_chats
                .iter()
                .find(|pane| pane.try_lock().map(|pane| pane.id == *id).unwrap_or(false))
            {
                let was_floating = pane.try_lock().map(|pane| pane.floating).unwrap_or(false);
                if was_floating {
                    self.state.settings.floating_chat_count =
                        self.state.settings.floating_chat_count.saturating_sub(1);
                    self.state.settings.save();
                }
            }
        }
        if !close_ids.is_empty() {
            self.extra_chats.retain(|pane| {
                pane.try_lock()
                    .map(|pane| !close_ids.contains(&pane.id))
                    .unwrap_or(true)
            });
        }
        for id in separate_ids {
            if let Some(pane) = self
                .extra_chats
                .iter()
                .find(|pane| pane.try_lock().map(|pane| pane.id == id).unwrap_or(false))
            {
                if let Ok(mut pane) = pane.lock() {
                    pane.separate = true;
                    pane.floating = false;
                }
            }
        }
        let current_floating = self
            .extra_chats
            .iter()
            .filter(|pane| pane.try_lock().map(|pane| pane.floating).unwrap_or(false))
            .count();
        self.state.settings.floating_chat_count = current_floating.min(3);
        let desired_floating = current_floating;
        if current_floating > desired_floating {
            let mut remove = current_floating - desired_floating;
            self.extra_chats.retain(|pane| {
                if remove > 0 && pane.try_lock().map(|pane| pane.floating).unwrap_or(false) {
                    remove -= 1;
                    false
                } else {
                    true
                }
            });
        }
    }
}

impl eframe::App for ZeroCodeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.icons.is_none() {
            self.icons = Some(IconSet::load(ctx));
        }
        let icons = self.icons.as_ref().expect("icons initialized").clone();
        apply_opencode_style(ctx, &self.state.settings.style);
        let settings = self.state.settings.clone();
        self.topbar(ctx, &settings, &icons);
        self.sidebar(ctx, &settings, &icons);
        self.right_panel(ctx, &settings, &icons);
        let mut settings_saved = false;
        let active_page = self.page;
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(settings.style.background.into_color32()))
            .show(ctx, |ui| match active_page {
                Page::Home => self.workspace(ui, &settings, &icons, ctx),
                Page::Search => Self::placeholder_page(
                    ui,
                    "Поиск сессий",
                    "Здесь появится поиск по вашим разговорам.",
                    &settings,
                    &icons,
                ),
                Page::Automations => Self::placeholder_page(
                    ui,
                    "Автоматизации",
                    "Создавайте повторяющиеся задачи для проекта.",
                    &settings,
                    &icons,
                ),
                Page::Settings => Self::settings_page(
                    ui,
                    &mut self.state.settings,
                    &mut self.settings_section,
                    &mut settings_saved,
                    &icons,
                    &mut self.accent_hex,
                ),
            });
        if settings_saved {
            self.state.settings.save();
            self.state.refresh_llm_client();
        }
    }
}
