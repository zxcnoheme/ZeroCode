use crate::app_state::AppState;
use crate::chat_view::ChatView;
use crate::icons::IconSet;
use crate::settings::AppSettings;
use eframe::egui;
use std::sync::{Arc, Mutex};
use std::time::Instant;

pub struct ChatPane {
    id: u64,
    title: String,
    state: AppState,
    view: ChatView,
    floating: bool,
    separate: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Home,
    Search,
    Automations,
    Settings,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SplitDir {
    /// Панели в ряд, разделитель вертикальный (split right).
    Row,
    /// Панели друг под другом, разделитель горизонтальный (split down).
    Column,
}

/// Дерево рабочих зон: листья — чаты, сплиты — делители с пропорцией.
enum SplitNode {
    Leaf(u64),
    Split {
        dir: SplitDir,
        ratio: f32,
        first: Box<SplitNode>,
        second: Box<SplitNode>,
    },
}

fn count_leaves(node: &SplitNode) -> usize {
    match node {
        SplitNode::Leaf(_) => 1,
        SplitNode::Split { first, second, .. } => count_leaves(first) + count_leaves(second),
    }
}

fn tree_contains(node: &SplitNode, target: u64) -> bool {
    match node {
        SplitNode::Leaf(id) => *id == target,
        SplitNode::Split { first, second, .. } => {
            tree_contains(first, target) || tree_contains(second, target)
        }
    }
}

fn split_in(node: &mut SplitNode, target: u64, dir: SplitDir, new_id: u64) -> bool {
    match node {
        SplitNode::Leaf(id) if *id == target => {
            *node = SplitNode::Split {
                dir,
                ratio: 0.5,
                first: Box::new(SplitNode::Leaf(target)),
                second: Box::new(SplitNode::Leaf(new_id)),
            };
            true
        }
        SplitNode::Leaf(_) => false,
        SplitNode::Split { first, second, .. } => {
            split_in(first, target, dir, new_id) || split_in(second, target, dir, new_id)
        }
    }
}

fn remove_leaf(node: SplitNode, target: u64) -> SplitNode {
    match node {
        SplitNode::Leaf(id) => SplitNode::Leaf(id),
        SplitNode::Split {
            dir,
            ratio,
            first,
            second,
        } => {
            let (first, second) = (*first, *second);
            if let SplitNode::Leaf(id) = &first {
                if *id == target {
                    return second;
                }
            }
            if let SplitNode::Leaf(id) = &second {
                if *id == target {
                    return first;
                }
            }
            SplitNode::Split {
                dir,
                ratio,
                first: Box::new(remove_leaf(first, target)),
                second: Box::new(remove_leaf(second, target)),
            }
        }
    }
}

fn first_leaf_id(node: &SplitNode) -> Option<u64> {
    match node {
        SplitNode::Leaf(id) => Some(*id),
        SplitNode::Split { first, .. } => first_leaf_id(first),
    }
}

/// Первый лист в ветке, которая займёт место закрываемой панели.
fn sibling_first_leaf(node: &SplitNode, target: u64) -> Option<u64> {
    match node {
        SplitNode::Leaf(_) => None,
        SplitNode::Split { first, second, .. } => {
            if let SplitNode::Leaf(id) = &**first {
                if *id == target {
                    return first_leaf_id(second);
                }
            }
            if let SplitNode::Leaf(id) = &**second {
                if *id == target {
                    return first_leaf_id(first);
                }
            }
            sibling_first_leaf(first, target).or_else(|| sibling_first_leaf(second, target))
        }
    }
}

enum PaneAction {
    Split {
        target: u64,
        dir: SplitDir,
        from_rect: egui::Rect,
    },
    Close(u64),
    Separate(u64),
}

/// Анимация рождения панели: новая панель «выливается» из рамки родительской.
struct SpawnAnim {
    id: u64,
    started: Instant,
    from_rect: Option<egui::Rect>,
    dir: SplitDir,
}

pub struct ZeroCodeApp {
    state: AppState,
    chat: ChatView,
    icons: Option<IconSet>,
    page: Page,
    settings_section: usize,
    accent_hex: String,
    sidebar_open: bool,
    right_panel_open: bool,
    maximized: bool,
    extra_chats: Vec<Arc<Mutex<ChatPane>>>,
    next_chat_id: u64,
    pending_close_ids: Arc<Mutex<Vec<u64>>>,
    tree: SplitNode,
    spawn_anim: Option<SpawnAnim>,
    last_page: Page,
    page_anim_start: Option<Instant>,
    import_status: String,
    catalog_rx:
        Option<crossbeam_channel::Receiver<Result<Vec<crate::settings::ProviderPreset>, String>>>,
}

impl Default for ZeroCodeApp {
    fn default() -> Self {
        let state = AppState::new();
        let accent = state.settings.style.accent;
        Self {
            state,
            chat: ChatView::default(),
            icons: None,
            page: Page::Home,
            settings_section: 0,
            accent_hex: format!("#{:02X}{:02X}{:02X}", accent.r, accent.g, accent.b),
            sidebar_open: true,
            right_panel_open: true,
            maximized: false,
            extra_chats: Vec::new(),
            next_chat_id: 1,
            pending_close_ids: Arc::new(Mutex::new(Vec::new())),
            tree: SplitNode::Leaf(0),
            spawn_anim: None,
            last_page: Page::Home,
            page_anim_start: None,
            import_status: String::new(),
            catalog_rx: None,
        }
    }
}

impl ZeroCodeApp {
    // ---------- helpers ----------

    fn hover_fill(settings: &AppSettings) -> egui::Color32 {
        blend(
            settings.style.element_bg.into_color32(),
            settings.style.text_main.into_color32(),
            0.10,
        )
    }

    fn tile_icon(
        ui: &mut egui::Ui,
        icons: &IconSet,
        name: &str,
        tint: egui::Color32,
        tooltip: &str,
        settings: &AppSettings,
    ) -> bool {
        let (rect, response) = ui.allocate_exact_size(egui::vec2(26.0, 26.0), egui::Sense::click());
        if response.hovered() {
            ui.painter()
                .rect_filled(rect, 6.0, Self::hover_fill(settings));
        }
        icons.paint(
            ui,
            name,
            egui::Rect::from_center_size(rect.center(), egui::vec2(14.0, 14.0)),
            tint,
        );
        response
            .on_hover_text(tooltip)
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
    }

    fn window_control(
        ui: &mut egui::Ui,
        kind: &str,
        color: egui::Color32,
        icons: &IconSet,
    ) -> egui::Response {
        let (rect, response) = ui.allocate_exact_size(egui::vec2(38.0, 28.0), egui::Sense::click());
        if response.hovered() {
            let hover = if kind == "close" {
                egui::Color32::from_rgb(196, 43, 48)
            } else {
                ui.visuals().widgets.hovered.weak_bg_fill
            };
            ui.painter().rect_filled(rect, 5.0, hover);
        }
        icons.paint(
            ui,
            kind,
            egui::Rect::from_center_size(rect.center(), egui::vec2(15.0, 15.0)),
            if kind == "close" && response.hovered() {
                egui::Color32::WHITE
            } else {
                color
            },
        );
        response
    }

    fn section_label(ui: &mut egui::Ui, label: &str, settings: &AppSettings) {
        ui.label(
            egui::RichText::new(label)
                .size(10.0)
                .strong()
                .color(settings.style.text_muted),
        );
    }

    fn field_label(ui: &mut egui::Ui, text: &str, muted: egui::Color32) {
        ui.label(egui::RichText::new(text).small().color(muted));
        ui.add_space(4.0);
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

    /// Сегментный переключатель для правой панели (right-to-left layout).
    fn segments_rtl(
        ui: &mut egui::Ui,
        settings: &AppSettings,
        options: &[&str],
        selected: &str,
        segment_width: f32,
    ) -> Option<String> {
        let accent = settings.style.accent.into_color32();
        let mut chosen = None;
        ui.spacing_mut().item_spacing.x = 3.0;
        for option in options.iter().rev() {
            let is_selected = *option == selected;
            let (rect, response) =
                ui.allocate_exact_size(egui::vec2(segment_width, 22.0), egui::Sense::click());
            let fill = if is_selected {
                accent.gamma_multiply(0.18)
            } else if response.hovered() {
                Self::hover_fill(settings)
            } else {
                settings.style.element_bg.into_color32()
            };
            ui.painter().rect_filled(rect, 6.0, fill);
            if is_selected {
                ui.painter().rect_stroke(
                    rect,
                    6.0,
                    egui::Stroke::new(1.0_f32, accent.gamma_multiply(0.55)),
                );
            }
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                *option,
                egui::FontId::proportional(10.5),
                if is_selected {
                    accent
                } else {
                    settings.style.text_secondary.into_color32()
                },
            );
            if response
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                chosen = Some(option.to_string());
            }
        }
        chosen
    }

    fn accent_button(
        ui: &mut egui::Ui,
        icons: &IconSet,
        label: &str,
        settings: &AppSettings,
    ) -> bool {
        ui.add_sized(
            [ui.available_width(), 34.0],
            egui::Button::image_and_text(
                icons.image("plus", 15.0, settings.style.background.into_color32()),
                egui::RichText::new(label).color(settings.style.background.into_color32()),
            )
            .fill(settings.style.accent.into_color32())
            .rounding(8.0),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
    }

    fn new_session(&mut self) {
        self.page = Page::Home;
        self.state.clear_chat();
        self.state.last_error = None;
    }

    /// Ресайз окна за края: своя верхняя панель остаётся, но окно тянется как обычное.
    /// Курсор у края (6px) меняет форму, нажатие запускает системный ресайз.
    fn edge_resize_window(ctx: &egui::Context) {
        use egui::viewport::ResizeDirection;
        let screen_rect = ctx.input(|i| i.screen_rect());
        let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else {
            return;
        };
        const MARGIN: f32 = 6.0;
        let near_left = pos.x - screen_rect.left() <= MARGIN;
        let near_right = screen_rect.right() - pos.x <= MARGIN;
        let near_top = pos.y - screen_rect.top() <= MARGIN;
        let near_bottom = screen_rect.bottom() - pos.y <= MARGIN;
        let (dir, cursor) = match (near_left, near_right, near_top, near_bottom) {
            (true, _, true, _) => (
                ResizeDirection::NorthWest,
                egui::CursorIcon::ResizeNorthWest,
            ),
            (_, true, true, _) => (
                ResizeDirection::NorthEast,
                egui::CursorIcon::ResizeNorthEast,
            ),
            (true, _, _, true) => (
                ResizeDirection::SouthWest,
                egui::CursorIcon::ResizeSouthWest,
            ),
            (_, true, _, true) => (
                ResizeDirection::SouthEast,
                egui::CursorIcon::ResizeSouthEast,
            ),
            (true, _, _, _) => (ResizeDirection::West, egui::CursorIcon::ResizeWest),
            (_, true, _, _) => (ResizeDirection::East, egui::CursorIcon::ResizeEast),
            (_, _, true, _) => (ResizeDirection::North, egui::CursorIcon::ResizeNorth),
            (_, _, _, true) => (ResizeDirection::South, egui::CursorIcon::ResizeSouth),
            _ => return,
        };
        ctx.set_cursor_icon(cursor);
        if ctx.input(|i| i.pointer.button_pressed(egui::PointerButton::Primary)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(dir));
        }
    }

    // ---------- topbar ----------

    /// Скачать каталог провайдеров с models.dev (источник каталога OpenCode) в фоне.
    fn start_catalog_download(&mut self) {
        if self.catalog_rx.is_some() {
            return;
        }
        let (tx, rx) = crossbeam_channel::unbounded();
        self.catalog_rx = Some(rx);
        self.import_status = "Скачиваю каталог models.dev…".to_string();
        std::thread::spawn(move || {
            let result: Result<Vec<crate::settings::ProviderPreset>, String> = (|| {
                let runtime = tokio::runtime::Runtime::new().map_err(|e| e.to_string())?;
                runtime.block_on(async {
                    let client = reqwest::Client::builder()
                        .timeout(std::time::Duration::from_secs(60))
                        .build()
                        .map_err(|e| e.to_string())?;
                    let doc: serde_json::Value = client
                        .get("https://models.dev/api.json")
                        .send()
                        .await
                        .map_err(|e| e.to_string())?
                        .json()
                        .await
                        .map_err(|e| e.to_string())?;
                    let mut presets = Vec::new();
                    if let Some(obj) = doc.as_object() {
                        for (key, pdata) in obj {
                            let name = pdata
                                .get("name")
                                .and_then(|n| n.as_str())
                                .unwrap_or(key)
                                .to_string();
                            let base_url = pdata
                                .get("api")
                                .and_then(|v| v.as_str())
                                .unwrap_or_default()
                                .to_string();
                            let model = pdata
                                .get("models")
                                .and_then(|m| m.as_object())
                                .and_then(|m| m.keys().next().cloned())
                                .unwrap_or_default();
                            let hint = pdata
                                .get("env")
                                .and_then(|e| e.as_array())
                                .map(|a| {
                                    a.iter()
                                        .filter_map(|v| v.as_str())
                                        .collect::<Vec<_>>()
                                        .join(", ")
                                })
                                .unwrap_or_default();
                            presets.push(crate::settings::ProviderPreset {
                                name,
                                base_url,
                                model,
                                hint,
                            });
                        }
                    }
                    Ok(presets)
                })
            })();
            let _ = tx.send(result);
        });
    }

    fn topbar(&mut self, ctx: &egui::Context, settings: &AppSettings, icons: &IconSet) {
        egui::TopBottomPanel::top("topbar")
            .frame(
                egui::Frame::none()
                    .fill(settings.style.panel_bg.into_color32())
                    .stroke(egui::Stroke::new(
                        1.0_f32,
                        settings.style.border_subtle.into_color32(),
                    ))
                    .inner_margin(egui::Margin::symmetric(10.0, 6.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if icons
                        .button(
                            ui,
                            "menu",
                            16.0,
                            settings.style.text_secondary.into_color32(),
                        )
                        .on_hover_text("Показать или скрыть левую панель (Ctrl+B)")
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

                    // Зона перетаскивания окна
                    let drag = ui.allocate_response(
                        egui::vec2((ui.available_width() - 200.0).max(0.0), 28.0),
                        egui::Sense::click_and_drag(),
                    );
                    if drag.drag_started() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }

                    let (panel_rect, panel_response) =
                        ui.allocate_exact_size(egui::vec2(28.0, 28.0), egui::Sense::click());
                    if panel_response.hovered() {
                        ui.painter()
                            .rect_filled(panel_rect, 5.0, Self::hover_fill(settings));
                    }
                    icons.paint(
                        ui,
                        "panel",
                        egui::Rect::from_center_size(panel_rect.center(), egui::vec2(17.0, 17.0)),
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

    // ---------- sidebar ----------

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
        let (rect, response) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 36.0), egui::Sense::click());
        let fill = if selected {
            settings.style.accent.into_color32().gamma_multiply(0.12)
        } else if response.hovered() {
            Self::hover_fill(settings)
        } else {
            egui::Color32::TRANSPARENT
        };
        ui.painter().rect_filled(rect, 8.0, fill);
        let icon_rect =
            egui::Rect::from_min_size(rect.min + egui::vec2(9.0, 9.0), egui::vec2(18.0, 18.0));
        icons.paint(ui, icon, icon_rect, color);
        ui.painter().text(
            egui::pos2(icon_rect.right() + 10.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(12.5),
            color,
        );
        if response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
        {
            self.page = page;
            self.state.active_sidebar_item = label.to_string();
        }
        ui.add_space(3.0);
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
                    .stroke(egui::Stroke::new(
                        1.0_f32,
                        settings.style.border_subtle.into_color32(),
                    ))
                    .inner_margin(egui::Margin::symmetric(12.0, 16.0)),
            )
            .show(ctx, |ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        let (mark, _) =
                            ui.allocate_exact_size(egui::vec2(30.0, 30.0), egui::Sense::hover());
                        ui.painter()
                            .rect_filled(mark, 8.0, settings.style.accent.into_color32());
                        ui.painter().text(
                            mark.center(),
                            egui::Align2::CENTER_CENTER,
                            "Z",
                            egui::FontId::proportional(15.0),
                            settings.style.background.into_color32(),
                        );
                        ui.add_space(6.0);
                        ui.label(
                            egui::RichText::new("ZeroCode")
                                .size(15.0)
                                .strong()
                                .color(settings.style.text_main),
                        );
                    });
                    ui.add_space(22.0);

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
                    ui.add_space(6.0);
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        let btn_w = (ui.available_width() - 40.0).max(80.0);
                        if ui
                            .add_sized(
                                [btn_w, 34.0],
                                egui::Button::image_and_text(
                                    icons.image(
                                        "plus",
                                        16.0,
                                        settings.style.background.into_color32(),
                                    ),
                                    egui::RichText::new("Новая сессия")
                                        .color(settings.style.background.into_color32()),
                                )
                                .fill(settings.style.accent.into_color32())
                                .rounding(8.0),
                            )
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .clicked()
                        {
                            self.new_session();
                        }
                        ui.add_space(6.0);
                        // Плюсик рядом: новая рабочая зона (главная панель делится пополам).
                        let can_add = count_leaves(&self.tree) < settings.max_panels.max(1);
                        let (rect, response) =
                            ui.allocate_exact_size(egui::vec2(34.0, 34.0), egui::Sense::click());
                        let fill = if response.hovered() && can_add {
                            Self::hover_fill(settings)
                        } else {
                            settings.style.element_bg.into_color32()
                        };
                        ui.painter().rect_filled(rect, 8.0, fill);
                        ui.painter().rect_stroke(
                            rect,
                            8.0,
                            egui::Stroke::new(1.0_f32, settings.style.border_subtle.into_color32()),
                        );
                        let tint = if can_add {
                            settings.style.text_main.into_color32()
                        } else {
                            settings.style.text_muted.into_color32().gamma_multiply(0.5)
                        };
                        icons.paint(ui, "plus", rect.shrink(9.0), tint);
                        if response
                            .on_hover_text("Новая рабочая зона")
                            .on_hover_cursor(if can_add {
                                egui::CursorIcon::PointingHand
                            } else {
                                egui::CursorIcon::Default
                            })
                            .clicked()
                            && can_add
                        {
                            self.page = Page::Home;
                            self.split_programmatic(settings);
                        }
                    });

                    ui.add_space(24.0);
                    Self::section_label(ui, "ЧЕРНОВИКИ", settings);
                    ui.add_space(8.0);
                    let draft_title = self
                        .state
                        .messages
                        .first()
                        .map(|m| m.content.chars().take(24).collect::<String>())
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| "Новая сессия".into());
                    let (rect, response) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), 46.0),
                        egui::Sense::click(),
                    );
                    let fill = if response.hovered() {
                        Self::hover_fill(settings)
                    } else {
                        settings.style.element_bg.into_color32()
                    };
                    ui.painter().rect_filled(rect, 8.0, fill);
                    let icon_rect = egui::Rect::from_min_size(
                        rect.min + egui::vec2(9.0, 9.0),
                        egui::vec2(28.0, 28.0),
                    );
                    ui.painter().rect_filled(
                        icon_rect,
                        7.0,
                        settings.style.accent.into_color32().gamma_multiply(0.20),
                    );
                    icons.paint(
                        ui,
                        "chat",
                        icon_rect.shrink(6.0),
                        settings.style.accent.into_color32(),
                    );
                    let text_pos = egui::pos2(icon_rect.right() + 9.0, rect.min.y + 9.0);
                    ui.painter().text(
                        text_pos,
                        egui::Align2::LEFT_TOP,
                        draft_title,
                        egui::FontId::proportional(12.0),
                        settings.style.text_main.into_color32(),
                    );
                    ui.painter().text(
                        egui::pos2(text_pos.x, text_pos.y + 17.0),
                        egui::Align2::LEFT_TOP,
                        "сейчас · ZeroCode",
                        egui::FontId::proportional(10.0),
                        settings.style.text_muted.into_color32(),
                    );
                    if response
                        .on_hover_text("Открыть черновик")
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked()
                    {
                        self.page = Page::Home;
                    }

                    ui.add_space(24.0);
                    Self::section_label(ui, "НЕДАВНИЕ", settings);
                    ui.add_space(8.0);
                    for (icon, title, project, time) in [
                        ("code", "Форк Opencode на Rust", "ZeroCode", "сейчас"),
                        ("automations", "Проверка автоматизации", "CheckVirus", "1 ч"),
                        ("cpu", "Декомпиляция проекта", "RustCopilot", "вчера"),
                    ] {
                        let (rect, response) = ui.allocate_exact_size(
                            egui::vec2(ui.available_width(), 40.0),
                            egui::Sense::click(),
                        );
                        if response.hovered() {
                            ui.painter()
                                .rect_filled(rect, 8.0, Self::hover_fill(settings));
                        }
                        let icon_rect = egui::Rect::from_min_size(
                            rect.min + egui::vec2(6.0, 6.0),
                            egui::vec2(28.0, 28.0),
                        );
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
                        ui.painter().text(
                            egui::pos2(icon_rect.right() + 9.0, rect.min.y + 7.0),
                            egui::Align2::LEFT_TOP,
                            title,
                            egui::FontId::proportional(12.0),
                            settings.style.text_secondary.into_color32(),
                        );
                        ui.painter().text(
                            egui::pos2(icon_rect.right() + 9.0, rect.min.y + 23.0),
                            egui::Align2::LEFT_TOP,
                            format!("{} · {}", project, time),
                            egui::FontId::proportional(10.0),
                            settings.style.text_muted.into_color32(),
                        );
                        if response
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .clicked()
                        {
                            self.page = Page::Home;
                        }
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
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            let (avatar, _) = ui
                                .allocate_exact_size(egui::vec2(34.0, 34.0), egui::Sense::hover());
                            ui.painter().circle_filled(
                                avatar.center(),
                                17.0,
                                settings.style.accent.into_color32().gamma_multiply(0.25),
                            );
                            ui.painter().text(
                                avatar.center(),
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

    // ---------- right panel ----------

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
                    .stroke(egui::Stroke::new(
                        1.0_f32,
                        settings.style.border_subtle.into_color32(),
                    ))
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
                            let (mark, _) = ui
                                .allocate_exact_size(egui::vec2(34.0, 34.0), egui::Sense::hover());
                            ui.painter()
                                .rect_filled(mark, 10.0, accent.gamma_multiply(0.22));
                            ui.painter().text(
                                mark.center(),
                                egui::Align2::CENTER_CENTER,
                                "Z",
                                egui::FontId::proportional(15.0),
                                accent,
                            );
                            ui.vertical(|ui| {
                                ui.label(
                                    egui::RichText::new(&session_title)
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
                let (model_rect, model_response) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), 44.0),
                    egui::Sense::click(),
                );
                let model_fill = if model_response.hovered() {
                    Self::hover_fill(settings)
                } else {
                    settings.style.element_bg.into_color32()
                };
                ui.painter().rect_filled(model_rect, 9.0, model_fill);
                let model_icon = egui::Rect::from_min_size(
                    model_rect.min + egui::vec2(8.0, 8.0),
                    egui::vec2(28.0, 28.0),
                );
                ui.painter()
                    .rect_filled(model_icon, 7.0, accent.gamma_multiply(0.16));
                icons.paint(ui, "cpu", model_icon.shrink(7.0), accent);
                let (model_title, model_sub) = match &provider {
                    Some(p) => (
                        if p.model.is_empty() {
                            "Модель не выбрана".to_string()
                        } else {
                            p.model.clone()
                        },
                        if p.name.is_empty() {
                            "Провайдер".to_string()
                        } else {
                            p.name.clone()
                        },
                    ),
                    None => (
                        "Модель не подключена".to_string(),
                        "Нажмите, чтобы настроить".to_string(),
                    ),
                };
                ui.painter().text(
                    egui::pos2(model_icon.right() + 10.0, model_rect.min.y + 8.0),
                    egui::Align2::LEFT_TOP,
                    model_title,
                    egui::FontId::proportional(12.0),
                    text,
                );
                ui.painter().text(
                    egui::pos2(model_icon.right() + 10.0, model_rect.min.y + 25.0),
                    egui::Align2::LEFT_TOP,
                    model_sub,
                    egui::FontId::proportional(10.0),
                    muted,
                );
                if model_response
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                {
                    self.page = Page::Settings;
                }

                ui.add_space(20.0);
                Self::section_label(ui, "ПРОЕКТ", settings);
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    icons.label(ui, "folder", 14.0, muted);
                    ui.label(egui::RichText::new(project_name).size(12.0).color(text));
                });
                if !project_path.is_empty() {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(project_path.clone())
                                .size(10.0)
                                .color(muted),
                        )
                        .truncate(),
                    )
                    .on_hover_text(project_path);
                }

                ui.add_space(20.0);
                Self::section_label(ui, "ПАРАМЕТРЫ", settings);
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Режим").small().color(muted));
                    let mut chosen = None;
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        chosen =
                            Self::segments_rtl(ui, settings, &["Build", "Plan"], &build_mode, 44.0);
                    });
                    if let Some(value) = chosen {
                        self.state.build_mode = value;
                    }
                });
                ui.add_space(7.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Усилие").small().color(muted));
                    let mut chosen = None;
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        chosen = Self::segments_rtl(
                            ui,
                            settings,
                            &["Low", "Medium", "High"],
                            &effort_mode,
                            40.0,
                        );
                    });
                    if let Some(value) = chosen {
                        self.state.effort_mode = value;
                    }
                });

                ui.add_space(18.0);
                if Self::accent_button(ui, icons, "Новая сессия", settings) {
                    self.new_session();
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if icons
                        .button_with_text(ui, "trash", "Очистить", secondary)
                        .on_hover_text("Очистить текущую сессию")
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked()
                    {
                        self.state.clear_chat();
                        self.state.last_error = None;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if icons
                            .button_with_text(ui, "settings", "Настройки", secondary)
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .clicked()
                        {
                            self.page = Page::Settings;
                        }
                    });
                });
                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new("Ctrl+N — новый чат · Ctrl+B — сайдбар")
                        .size(10.0)
                        .color(muted),
                );
            });
    }

    // ---------- placeholder pages ----------

    fn placeholder_page(
        ui: &mut egui::Ui,
        title: &str,
        subtitle: &str,
        settings: &AppSettings,
        icons: &IconSet,
    ) {
        let w = ui.available_width();
        let h = ui.available_height();
        let text = settings.style.text_main.into_color32();
        let secondary = settings.style.text_secondary.into_color32();
        let muted = settings.style.text_muted.into_color32();
        let accent = settings.style.accent.into_color32();
        ui.allocate_ui_with_layout(
            egui::vec2(w, h),
            egui::Layout::top_down(egui::Align::Center),
            |ui| {
                ui.add_space((h * 0.22).max(80.0));
                let (icon_rect, _) =
                    ui.allocate_exact_size(egui::vec2(56.0, 56.0), egui::Sense::hover());
                ui.painter()
                    .rect_filled(icon_rect, 16.0, accent.gamma_multiply(0.14));
                icons.paint(ui, "info", icon_rect.shrink(14.0), accent);
                ui.add_space(14.0);
                ui.label(egui::RichText::new(title).size(24.0).strong().color(text));
                ui.add_space(8.0);
                ui.label(egui::RichText::new(subtitle).color(secondary));
                ui.add_space(14.0);
                let pill_galley = ui.painter().layout_no_wrap(
                    "В разработке".to_owned(),
                    egui::FontId::proportional(10.5),
                    muted,
                );
                let pill_size =
                    egui::vec2(pill_galley.size().x + 22.0, pill_galley.size().y + 10.0);
                let (pill_rect, _) = ui.allocate_exact_size(pill_size, egui::Sense::hover());
                ui.painter().rect_filled(
                    pill_rect,
                    pill_size.y * 0.5,
                    settings.style.element_bg.into_color32(),
                );
                ui.painter()
                    .galley(pill_rect.min + egui::vec2(11.0, 5.0), pill_galley, muted);
            },
        );
    }

    // ---------- chats management ----------

    fn add_chat(&mut self, settings: &AppSettings, floating: bool, separate: bool) -> u64 {
        let id = self.next_chat_id;
        self.next_chat_id = self.next_chat_id.saturating_add(1);
        let mut state = AppState::new();
        state.settings = settings.clone();
        state.current_session = Some(format!("Сессия {id}"));
        self.extra_chats.push(Arc::new(Mutex::new(ChatPane {
            id,
            title: format!("Сессия {id}"),
            state,
            view: ChatView::default(),
            floating,
            separate,
        })));
        id
    }

    fn detach_main_chat(&mut self, settings: &AppSettings) {
        let id = self.next_chat_id;
        self.next_chat_id = self.next_chat_id.saturating_add(1);
        let mut state = AppState::new();
        state.settings = settings.clone();
        state.current_session = Some(format!("Сессия {id}"));
        state.messages = std::mem::take(&mut self.state.messages);
        state.input_text = std::mem::take(&mut self.state.input_text);
        self.extra_chats.push(Arc::new(Mutex::new(ChatPane {
            id,
            title: "Главная сессия".into(),
            state,
            view: ChatView::default(),
            floating: false,
            separate: true,
        })));
    }

    /// Программный сплит главной панели (Ctrl+N).
    fn split_programmatic(&mut self, settings: &AppSettings) {
        if count_leaves(&self.tree) >= settings.max_panels.max(1) {
            return;
        }
        let new_id = self.add_chat(settings, false, false);
        split_in(&mut self.tree, 0, SplitDir::Row, new_id);
        self.spawn_anim = Some(SpawnAnim {
            id: new_id,
            started: Instant::now(),
            from_rect: None,
            dir: SplitDir::Row,
        });
    }

    // ---------- workspace ----------

    // ---------- workspace: свободный сплит панелей ----------

    fn pane_handle(&self, id: u64) -> Option<Arc<Mutex<ChatPane>>> {
        self.extra_chats
            .iter()
            .find(|p| {
                p.try_lock()
                    .map(|g| g.id == id && !g.floating && !g.separate)
                    .unwrap_or(false)
            })
            .cloned()
    }

    /// Кнопка сплита в заголовке: контур панели, разрезанный пополам.
    fn split_icon_button(
        ui: &mut egui::Ui,
        settings: &AppSettings,
        down: bool,
        enabled: bool,
        tooltip: &str,
    ) -> bool {
        let (rect, response) = ui.allocate_exact_size(egui::vec2(26.0, 26.0), egui::Sense::click());
        let tint = if enabled {
            settings.style.text_secondary.into_color32()
        } else {
            settings
                .style
                .text_muted
                .into_color32()
                .gamma_multiply(0.45)
        };
        if response.hovered() && enabled {
            ui.painter()
                .rect_filled(rect, 6.0, Self::hover_fill(settings));
        }
        let inner = rect.shrink(6.5);
        let painter = ui.painter();
        painter.rect_stroke(inner, 2.0, egui::Stroke::new(1.5_f32, tint));
        let c = inner.center();
        let stroke = egui::Stroke::new(1.5_f32, tint);
        if down {
            painter.line_segment(
                [egui::pos2(inner.min.x, c.y), egui::pos2(inner.max.x, c.y)],
                stroke,
            );
        } else {
            painter.line_segment(
                [egui::pos2(c.x, inner.min.y), egui::pos2(c.x, inner.max.y)],
                stroke,
            );
        }
        response
            .on_hover_text(tooltip)
            .on_hover_cursor(if enabled {
                egui::CursorIcon::PointingHand
            } else {
                egui::CursorIcon::Default
            })
            .clicked()
            && enabled
    }

    fn render_leaf(
        &mut self,
        ui: &mut egui::Ui,
        id: u64,
        rect: egui::Rect,
        settings: &AppSettings,
        icons: &IconSet,
        actions: &mut Vec<PaneAction>,
        leaves: usize,
    ) {
        // Анимация рождения: вид и скорость — из настроек.
        let mut display_rect = rect;
        let mut opacity = 1.0_f32;
        let anim = self
            .spawn_anim
            .as_ref()
            .filter(|a| a.id == id)
            .map(|a| (a.started, a.from_rect, a.dir));
        if let Some((started, from_rect, dir)) = anim {
            let speed = settings.animation_speed.clamp(0.4, 2.5);
            let p = (started.elapsed().as_secs_f32() / (0.28 / speed)).clamp(0.0, 1.0);
            let e = 1.0 - (1.0 - p).powi(3);
            match settings.spawn_animation.as_str() {
                "fade" => {
                    opacity = e;
                }
                "slide" => {
                    let delta = match dir {
                        SplitDir::Row => egui::vec2(rect.width() * 0.35 * (1.0 - e), 0.0),
                        SplitDir::Column => egui::vec2(0.0, rect.height() * 0.35 * (1.0 - e)),
                    };
                    display_rect = rect.translate(delta);
                }
                "none" => {}
                _ => {
                    // pour: раскрытие из рамки родителя
                    let from = from_rect
                        .unwrap_or_else(|| rect.shrink(rect.width().min(rect.height()) * 0.22));
                    display_rect = egui::Rect::from_min_max(
                        egui::pos2(
                            from.min.x + (rect.min.x - from.min.x) * e,
                            from.min.y + (rect.min.y - from.min.y) * e,
                        ),
                        egui::pos2(
                            from.max.x + (rect.max.x - from.max.x) * e,
                            from.max.y + (rect.max.y - from.max.y) * e,
                        ),
                    );
                }
            }
            if p < 1.0 {
                ui.ctx().request_repaint();
            } else {
                self.spawn_anim = None;
            }
        }
        if !settings.animations_enabled {
            opacity = 1.0;
            display_rect = rect;
            self.spawn_anim = None;
        }

        let can_split = leaves < settings.max_panels.max(1);
        let title = if id == 0 {
            "Главная сессия".to_string()
        } else {
            self.pane_handle(id)
                .and_then(|p| p.try_lock().ok().map(|g| g.title.clone()))
                .unwrap_or_else(|| "Сессия".into())
        };

        ui.allocate_new_ui(egui::UiBuilder::new().max_rect(display_rect), |ui| {
            ui.set_opacity(opacity);
            egui::Frame::none()
                .fill(settings.style.panel_bg.into_color32())
                .stroke(egui::Stroke::new(
                    1.0_f32,
                    settings.style.border_subtle.into_color32(),
                ))
                .rounding(settings.style.radius)
                .inner_margin(egui::Margin::same(12.0))
                .show(ui, |ui| {
                    ui.set_min_size(display_rect.size() - egui::vec2(24.0, 24.0));
                    ui.set_min_width(ui.available_width());
                    ui.horizontal(|ui| {
                        icons.label(ui, "chat", 15.0, settings.style.accent.into_color32());
                        let title_width = (ui.available_width() - 110.0).max(40.0);
                        let (title_rect, title_response) = ui.allocate_exact_size(
                            egui::vec2(title_width, 20.0),
                            egui::Sense::drag(),
                        );
                        ui.painter().with_clip_rect(title_rect).text(
                            egui::pos2(title_rect.left(), title_rect.center().y),
                            egui::Align2::LEFT_CENTER,
                            &title,
                            egui::FontId::proportional(12.5),
                            settings.style.text_main.into_color32(),
                        );
                        let is_dragged = title_response.dragged();
                        let is_hovered = title_response.hovered();
                        let is_stopped = title_response.drag_stopped();
                        title_response.on_hover_text(format!(
                            "{title}\nПотяните за заголовок, чтобы вынести панель в отдельное окно"
                        ));
                        // Tear-off: призрак панели следует за курсором во время перетаскивания.
                        if is_dragged {
                            if let Some(pos) = ui.ctx().input(|i| i.pointer.hover_pos()) {
                                let ghost_title = title.clone();
                                egui::Area::new(egui::Id::new(("teardrop", id)))
                                    .fixed_pos(pos + egui::vec2(14.0, 12.0))
                                    .order(egui::Order::Foreground)
                                    .show(ui.ctx(), |ui| {
                                        ui.set_opacity(0.85);
                                        egui::Frame::none()
                                            .fill(settings.style.panel_bg.into_color32())
                                            .stroke(egui::Stroke::new(
                                                1.5_f32,
                                                settings.style.accent.into_color32(),
                                            ))
                                            .rounding(8.0)
                                            .inner_margin(egui::Margin::symmetric(12.0, 8.0))
                                            .show(ui, |ui| {
                                                ui.horizontal(|ui| {
                                                    icons.label(
                                                        ui,
                                                        "chat",
                                                        14.0,
                                                        settings.style.accent.into_color32(),
                                                    );
                                                    ui.label(
                                                        egui::RichText::new(ghost_title)
                                                            .small()
                                                            .strong()
                                                            .color(settings.style.text_main),
                                                    );
                                                });
                                            });
                                    });
                            }
                            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                        }
                        if is_hovered && !is_dragged {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
                        }
                        if is_stopped {
                            let screen_rect = ui.ctx().input(|i| i.screen_rect());
                            let outside = ui
                                .ctx()
                                .input(|i| i.pointer.hover_pos())
                                .map_or(false, |pos| !screen_rect.contains(pos));
                            if outside {
                                actions.push(PaneAction::Separate(id));
                            }
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if id != 0 {
                                if Self::tile_icon(
                                    ui,
                                    icons,
                                    "close",
                                    settings.style.text_muted.into_color32(),
                                    "Закрыть панель",
                                    settings,
                                ) {
                                    actions.push(PaneAction::Close(id));
                                }
                                if Self::tile_icon(
                                    ui,
                                    icons,
                                    "window-tabs",
                                    settings.style.text_muted.into_color32(),
                                    "Открыть в отдельном окне",
                                    settings,
                                ) {
                                    actions.push(PaneAction::Separate(id));
                                }
                            }
                            let right_tip_owned;
                            let down_tip_owned;
                            let right_tip = if can_split {
                                "Разделить панель: новая сессия справа"
                            } else {
                                right_tip_owned =
                                    format!("Максимум {} панелей", settings.max_panels.max(1));
                                &right_tip_owned
                            };
                            let down_tip = if can_split {
                                "Разделить панель: новая сессия снизу"
                            } else {
                                down_tip_owned =
                                    format!("Максимум {} панелей", settings.max_panels.max(1));
                                &down_tip_owned
                            };
                            if Self::split_icon_button(ui, settings, true, can_split, down_tip) {
                                actions.push(PaneAction::Split {
                                    target: id,
                                    dir: SplitDir::Column,
                                    from_rect: rect,
                                });
                            }
                            if Self::split_icon_button(ui, settings, false, can_split, right_tip) {
                                actions.push(PaneAction::Split {
                                    target: id,
                                    dir: SplitDir::Row,
                                    from_rect: rect,
                                });
                            }
                        });
                    });
                    ui.separator();
                    if id == 0 {
                        if leaves == 1 {
                            self.chat.ui(ui, &mut self.state, settings, icons);
                        } else {
                            self.chat.compact_ui(ui, &mut self.state, settings, icons);
                        }
                    } else if let Some(pane) = self.pane_handle(id) {
                        if let Ok(mut pane) = pane.try_lock() {
                            let ChatPane { state, view, .. } = &mut *pane;
                            view.compact_ui(ui, state, settings, icons);
                        }
                    }
                });
        });
    }

    fn render_divider(
        &mut self,
        ui: &mut egui::Ui,
        sep_rect: egui::Rect,
        node_rect: egui::Rect,
        dir: SplitDir,
        ratio: &mut f32,
        settings: &AppSettings,
    ) {
        let gap = settings.panel_gap.clamp(0.0, 24.0);
        ui.allocate_new_ui(egui::UiBuilder::new().max_rect(sep_rect), |ui| {
            let (_, response) = ui.allocate_exact_size(sep_rect.size(), egui::Sense::drag());
            let active = response.hovered() || response.dragged();
            let color = if active {
                settings.style.accent.into_color32().gamma_multiply(0.85)
            } else {
                settings
                    .style
                    .border_subtle
                    .into_color32()
                    .gamma_multiply(0.8)
            };
            let line = match dir {
                SplitDir::Row => egui::Rect::from_center_size(
                    sep_rect.center(),
                    egui::vec2(1.5, sep_rect.height()),
                ),
                SplitDir::Column => egui::Rect::from_center_size(
                    sep_rect.center(),
                    egui::vec2(sep_rect.width(), 1.5),
                ),
            };
            ui.painter().rect_filled(line, 1.0, color);
            if active {
                ui.ctx().set_cursor_icon(match dir {
                    SplitDir::Row => egui::CursorIcon::ResizeHorizontal,
                    SplitDir::Column => egui::CursorIcon::ResizeVertical,
                });
            }
            if response.dragged() && self.spawn_anim.is_none() {
                if let Some(pos) = ui.ctx().input(|i| i.pointer.hover_pos()) {
                    match dir {
                        SplitDir::Row => {
                            let inner = (node_rect.width() - gap).max(1.0);
                            let min_size = settings.panel_min_size.clamp(60.0, 400.0);
                            let w1 = (pos.x - node_rect.min.x)
                                .clamp(min_size, (inner - min_size).max(min_size));
                            *ratio = w1 / inner;
                        }
                        SplitDir::Column => {
                            let inner = (node_rect.height() - gap).max(1.0);
                            let min_size = settings.panel_min_size.clamp(60.0, 400.0);
                            let h1 = (pos.y - node_rect.min.y)
                                .clamp(min_size, (inner - min_size).max(min_size));
                            *ratio = h1 / inner;
                        }
                    }
                }
            }
        });
    }

    fn render_node(
        &mut self,
        ui: &mut egui::Ui,
        node: &mut SplitNode,
        rect: egui::Rect,
        settings: &AppSettings,
        icons: &IconSet,
        actions: &mut Vec<PaneAction>,
        leaves: usize,
    ) {
        let gap = settings.panel_gap.clamp(0.0, 24.0);
        match node {
            SplitNode::Leaf(id) => {
                let id = *id;
                self.render_leaf(ui, id, rect, settings, icons, actions, leaves);
            }
            SplitNode::Split {
                dir,
                ratio,
                first,
                second,
            } => {
                let dir = *dir;
                let (rect_a, sep_rect, rect_b) = match dir {
                    SplitDir::Row => {
                        let inner = (rect.width() - gap).max(1.0);
                        let w1 = inner * *ratio;
                        (
                            egui::Rect::from_min_size(rect.min, egui::vec2(w1, rect.height())),
                            egui::Rect::from_min_size(
                                egui::pos2(rect.min.x + w1, rect.min.y),
                                egui::vec2(gap, rect.height()),
                            ),
                            egui::Rect::from_min_size(
                                egui::pos2(rect.min.x + w1 + gap, rect.min.y),
                                egui::vec2(inner - w1, rect.height()),
                            ),
                        )
                    }
                    SplitDir::Column => {
                        let inner = (rect.height() - gap).max(1.0);
                        let h1 = inner * *ratio;
                        (
                            egui::Rect::from_min_size(rect.min, egui::vec2(rect.width(), h1)),
                            egui::Rect::from_min_size(
                                egui::pos2(rect.min.x, rect.min.y + h1),
                                egui::vec2(rect.width(), gap),
                            ),
                            egui::Rect::from_min_size(
                                egui::pos2(rect.min.x, rect.min.y + h1 + gap),
                                egui::vec2(rect.width(), inner - h1),
                            ),
                        )
                    }
                };
                self.render_node(ui, first, rect_a, settings, icons, actions, leaves);
                self.render_divider(ui, sep_rect, rect, dir, ratio, settings);
                self.render_node(ui, second, rect_b, settings, icons, actions, leaves);
            }
        }
    }

    fn apply_actions(&mut self, actions: Vec<PaneAction>, settings: &AppSettings) {
        for action in actions {
            match action {
                PaneAction::Split {
                    target,
                    dir,
                    from_rect,
                } => {
                    if count_leaves(&self.tree) < settings.max_panels.max(1)
                        && tree_contains(&self.tree, target)
                    {
                        let new_id = self.add_chat(settings, false, false);
                        split_in(&mut self.tree, target, dir, new_id);
                        self.spawn_anim = Some(SpawnAnim {
                            id: new_id,
                            started: Instant::now(),
                            from_rect: Some(from_rect),
                            dir,
                        });
                    }
                }
                PaneAction::Close(id) => {
                    // Сосед «подпрыгнет» анимацией расширения на освободившееся место.
                    let sibling = sibling_first_leaf(&self.tree, id);
                    self.extra_chats.retain(|pane| {
                        pane.try_lock()
                            .map(|g| g.id != id || g.floating || g.separate)
                            .unwrap_or(true)
                    });
                    if id != 0 {
                        let tree = std::mem::replace(&mut self.tree, SplitNode::Leaf(0));
                        self.tree = remove_leaf(tree, id);
                        if settings.animations_enabled {
                            if let Some(sib) = sibling {
                                self.spawn_anim = Some(SpawnAnim {
                                    id: sib,
                                    started: Instant::now(),
                                    from_rect: None,
                                    dir: SplitDir::Row,
                                });
                            }
                        }
                    }
                }
                PaneAction::Separate(id) => {
                    if id == 0 {
                        self.detach_main_chat(settings);
                        continue;
                    }
                    for pane_handle in &self.extra_chats {
                        if let Ok(mut pane) = pane_handle.try_lock() {
                            if pane.id == id {
                                pane.separate = true;
                                pane.floating = false;
                            }
                        }
                    }
                    if id != 0 {
                        let tree = std::mem::replace(&mut self.tree, SplitNode::Leaf(0));
                        self.tree = remove_leaf(tree, id);
                    }
                }
            }
        }
    }

    fn workspace(
        &mut self,
        ui: &mut egui::Ui,
        settings: &AppSettings,
        icons: &IconSet,
        ctx: &egui::Context,
    ) {
        let leaves = count_leaves(&self.tree);

        let panes = self.extra_chats.clone();
        let mut actions: Vec<PaneAction> = Vec::new();
        let body = ui.available_rect_before_wrap();
        let mut tree = std::mem::replace(&mut self.tree, SplitNode::Leaf(0));
        self.render_node(
            ui,
            &mut tree,
            body.shrink(2.0),
            settings,
            icons,
            &mut actions,
            leaves,
        );
        self.tree = tree;
        self.apply_actions(actions, settings);

        // Мини-чаты поверх и отдельные окна Windows
        let mut close_ids: Vec<u64> = Vec::new();
        if let Ok(mut pending) = self.pending_close_ids.try_lock() {
            if !pending.is_empty() {
                close_ids.append(&mut pending);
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
                let offset = ((id - 1) % 3) as f32;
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
                .default_size(egui::vec2(400.0, 460.0))
                .min_width(360.0)
                .max_width(460.0)
                .default_pos(egui::pos2(
                    (ui.max_rect().right() - 424.0 - offset * 24.0).max(8.0),
                    ui.max_rect().top() + 24.0 + offset * 28.0,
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
                    view.compact_ui(ui, state, settings, icons);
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
                    .with_position([160.0, 120.0])
                    .with_decorations(false);
                let separate_handle = pane_handle.clone();
                let sink = close_sink.clone();
                let icons_clone = icons.clone();
                let settings_clone = settings.clone();
                let parent_ctx = ctx.clone();
                drop(pane);
                ctx.show_viewport_deferred(viewport_id, builder, move |viewport_ctx, _class| {
                    if viewport_ctx.input(|input| input.viewport().close_requested()) {
                        if let Ok(mut ids) = sink.lock() {
                            ids.push(id);
                        }
                        parent_ctx.request_repaint();
                        return;
                    }
                    if let Ok(mut pane) = separate_handle.try_lock() {
                        crate::style::apply_style(viewport_ctx, &settings_clone.style);
                        // Своя верхняя панель вместо виндовой рамки.
                        egui::TopBottomPanel::top("sep-topbar")
                            .frame(
                                egui::Frame::none()
                                    .fill(settings_clone.style.panel_bg.into_color32())
                                    .stroke(egui::Stroke::new(
                                        1.0_f32,
                                        settings_clone.style.border_subtle.into_color32(),
                                    ))
                                    .inner_margin(egui::Margin::symmetric(10.0, 5.0)),
                            )
                            .show(viewport_ctx, |ui| {
                                ui.horizontal(|ui| {
                                    icons_clone.label(
                                        ui,
                                        "chat",
                                        15.0,
                                        settings_clone.style.accent.into_color32(),
                                    );
                                    ui.label(
                                        egui::RichText::new(&pane.title)
                                            .size(12.5)
                                            .strong()
                                            .color(settings_clone.style.text_main),
                                    );
                                    let drag = ui.allocate_response(
                                        egui::vec2((ui.available_width() - 80.0).max(0.0), 24.0),
                                        egui::Sense::click_and_drag(),
                                    );
                                    if drag.drag_started() {
                                        viewport_ctx
                                            .send_viewport_cmd(egui::ViewportCommand::StartDrag);
                                    }
                                    if Self::window_control(
                                        ui,
                                        "minimize",
                                        settings_clone.style.text_secondary.into_color32(),
                                        &icons_clone,
                                    )
                                    .clicked()
                                    {
                                        viewport_ctx.send_viewport_cmd(
                                            egui::ViewportCommand::Minimized(true),
                                        );
                                    }
                                    if Self::window_control(
                                        ui,
                                        "close",
                                        settings_clone.style.text_secondary.into_color32(),
                                        &icons_clone,
                                    )
                                    .clicked()
                                    {
                                        viewport_ctx
                                            .send_viewport_cmd(egui::ViewportCommand::Close);
                                    }
                                });
                            });
                        egui::CentralPanel::default()
                            .frame(
                                egui::Frame::none()
                                    .fill(settings_clone.style.background.into_color32()),
                            )
                            .show(viewport_ctx, |ui| {
                                let ChatPane { state, view, .. } = &mut *pane;
                                view.compact_ui(ui, state, &settings_clone, &icons_clone);
                            });
                    }
                    Self::edge_resize_window(viewport_ctx);
                });
            }
        }

        if !close_ids.is_empty() {
            self.extra_chats.retain(|pane| {
                if let Ok(p) = pane.try_lock() {
                    !(close_ids.contains(&p.id) && (p.floating || p.separate))
                } else {
                    true
                }
            });
        }
    }

    // ---------- settings page ----------

    fn settings_page(
        ui: &mut egui::Ui,
        settings: &mut AppSettings,
        section: &mut usize,
        saved: &mut bool,
        icons: &IconSet,
        accent_hex: &mut String,
        import_status: &mut String,
        start_catalog: &mut bool,
        catalog_loading: bool,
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
                    ui.label(
                        egui::RichText::new("Настройки")
                            .size(28.0)
                            .strong()
                            .color(text),
                    );
                    ui.label(
                        egui::RichText::new(
                            "Настройте внешний вид и подключение моделей.",
                        )
                        .color(muted),
                    );
                    ui.add_space(24.0);
                    ui.horizontal(|ui| {
                        for (i, label) in
                            ["Основные", "Внешний вид", "Провайдеры"].iter().enumerate()
                        {
                            if ui.selectable_label(*section == i, *label).clicked() {
                                *section = i;
                            }
                            ui.add_space(4.0);
                        }
                    });
                    ui.add_space(16.0);

                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            match *section {
                                0 => {
                                    Self::settings_heading(
                                        ui,
                                        "Основные",
                                        "Язык и поведение приложения",
                                        text,
                                        muted,
                                    );
                                    Self::field_label(ui, "Язык", muted);
                                    egui::ComboBox::from_id_salt("settings_language")
                                        .selected_text(&settings.language)
                                        .width(300.0)
                                        .show_ui(ui, |ui| {
                                            ui.selectable_value(
                                                &mut settings.language,
                                                "Русский".into(),
                                                "Русский",
                                            );
                                            ui.selectable_value(
                                                &mut settings.language,
                                                "English".into(),
                                                "English",
                                            );
                                        });
                                    ui.add_space(18.0);
                                    Self::field_label(ui, "Среда по умолчанию", muted);
                                    egui::ComboBox::from_id_salt("settings_environment")
                                        .selected_text(&settings.default_environment)
                                        .width(340.0)
                                        .show_ui(ui, |ui| {
                                            for option in [
                                                "Последнее использование в проекте",
                                                "Только этот проект",
                                                "Все проекты",
                                            ] {
                                                ui.selectable_value(
                                                    &mut settings.default_environment,
                                                    option.to_string(),
                                                    option,
                                                );
                                            }
                                        });
                                    ui.add_space(18.0);
                                    ui.checkbox(
                                        &mut settings.auto_accept_decisions,
                                        "Автоматически принимать решения",
                                    );
                                    ui.checkbox(
                                        &mut settings.agent_in_editor,
                                        "Показывать выбор агента в редакторе",
                                    );
                                    ui.checkbox(
                                        &mut settings.keep_side_panel,
                                        "Сохранять боковую панель между сессиями",
                                    );
                                    ui.checkbox(
                                        &mut settings.spell_check,
                                        "Проверка орфографии",
                                    );
                                }
                                1 => {
                                    Self::settings_heading(
                                        ui,
                                        "Внешний вид",
                                        "Настройте цветовую схему и плотность интерфейса",
                                        text,
                                        muted,
                                    );
                                    ui.label(
                                        egui::RichText::new("ТЕМА")
                                            .size(10.0)
                                            .strong()
                                            .color(muted),
                                    );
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
                                            let (card, response) = ui.allocate_exact_size(
                                                egui::vec2(152.0, 64.0),
                                                egui::Sense::click(),
                                            );
                                            let fill = if response.hovered() {
                                                Self::hover_fill(settings)
                                            } else {
                                                settings.style.panel_bg.into_color32()
                                            };
                                            ui.painter().rect_filled(card, 10.0, fill);
                                            ui.painter().rect_stroke(
                                                card,
                                                10.0,
                                                egui::Stroke::new(
                                                    if selected { 1.5 } else { 1.0 },
                                                    if selected {
                                                        accent
                                                    } else {
                                                        settings
                                                            .style
                                                            .border_subtle
                                                            .into_color32()
                                                    },
                                                ),
                                            );
                                            let swatch = egui::Rect::from_min_size(
                                                card.min + egui::vec2(10.0, 14.0),
                                                egui::vec2(44.0, 36.0),
                                            );
                                            ui.painter().rect_filled(swatch, 7.0, color);
                                            ui.painter().rect_filled(
                                                egui::Rect::from_min_size(
                                                    swatch.min + egui::vec2(12.0, 11.0),
                                                    egui::vec2(20.0, 4.0),
                                                ),
                                                2.0,
                                                egui::Color32::WHITE.gamma_multiply(0.85),
                                            );
                                            ui.painter().rect_filled(
                                                egui::Rect::from_min_size(
                                                    swatch.min + egui::vec2(12.0, 21.0),
                                                    egui::vec2(14.0, 4.0),
                                                ),
                                                2.0,
                                                egui::Color32::WHITE.gamma_multiply(0.55),
                                            );
                                            let label_x = if selected {
                                                swatch.right() + 22.0
                                            } else {
                                                swatch.right() + 8.0
                                            };
                                            if selected {
                                                icons.paint(
                                                    ui,
                                                    "check-circle",
                                                    egui::Rect::from_center_size(
                                                        egui::pos2(
                                                            swatch.right() + 12.0,
                                                            card.center().y,
                                                        ),
                                                        egui::vec2(15.0, 15.0),
                                                    ),
                                                    accent,
                                                );
                                            }
                                            ui.painter().text(
                                                egui::pos2(label_x, card.center().y),
                                                egui::Align2::LEFT_CENTER,
                                                title,
                                                egui::FontId::proportional(12.0),
                                                if selected {
                                                    text
                                                } else {
                                                    settings.style.text_secondary.into_color32()
                                                },
                                            );
                                            if response
                                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                                .clicked()
                                            {
                                                settings.appearance = id.to_string();
                                                settings.style.apply_appearance(id);
                                                *accent_hex = format!(
                                                    "#{:02X}{:02X}{:02X}",
                                                    settings.style.accent.r,
                                                    settings.style.accent.g,
                                                    settings.style.accent.b
                                                );
                                                settings.theme = if id == "paper" {
                                                    "light"
                                                } else {
                                                    "dark"
                                                }
                                                .to_string();
                                            }
                                        }
                                    });
                                    ui.add_space(22.0);
                                    ui.label(
                                        egui::RichText::new("ТОЧНАЯ НАСТРОЙКА")
                                            .size(10.0)
                                            .strong()
                                            .color(muted),
                                    );
                                    ui.add_space(8.0);
                                    ui.horizontal(|ui| {
                                        icons.label(
                                            ui,
                                            "palette",
                                            16.0,
                                            settings.style.accent.into_color32(),
                                        );
                                        ui.label(
                                            egui::RichText::new("Цвет акцента").color(text),
                                        );
                                    });
                                    ui.horizontal(|ui| {
                                        let current_accent =
                                            settings.style.accent.into_color32();
                                        for swatch in [
                                            egui::Color32::from_rgb(227, 164, 125),
                                            egui::Color32::from_rgb(130, 158, 235),
                                            egui::Color32::from_rgb(134, 189, 145),
                                            egui::Color32::from_rgb(224, 144, 169),
                                            egui::Color32::from_rgb(194, 168, 232),
                                            egui::Color32::from_rgb(225, 191, 103),
                                        ] {
                                            let (rect, response) = ui.allocate_exact_size(
                                                egui::vec2(28.0, 28.0),
                                                egui::Sense::click(),
                                            );
                                            if current_accent == swatch {
                                                ui.painter().circle_stroke(
                                                    rect.center(),
                                                    13.0,
                                                    egui::Stroke::new(1.5_f32, text),
                                                );
                                            }
                                            ui.painter()
                                                .circle_filled(rect.center(), 9.0, swatch);
                                            if response
                                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                                .clicked()
                                            {
                                                settings.style.accent =
                                                    crate::settings::RgbaColor::from_color32(
                                                        swatch,
                                                    );
                                                settings.style.primary =
                                                    settings.style.accent;
                                            }
                                        }
                                        ui.add_space(8.0);
                                        let mut color =
                                            settings.style.accent.into_color32();
                                        ui.scope(|ui| {
                                            ui.spacing_mut().interact_size =
                                                egui::vec2(28.0, 28.0);
                                            if egui::color_picker::color_edit_button_srgba(
                                                ui,
                                                &mut color,
                                                egui::color_picker::Alpha::Opaque,
                                            )
                                            .changed()
                                            {
                                                settings.style.accent =
                                                    crate::settings::RgbaColor::from_color32(
                                                        color,
                                                    );
                                                settings.style.primary =
                                                    settings.style.accent;
                                            }
                                        });
                                    });
                                    ui.add_space(8.0);
                                    ui.label(
                                        egui::RichText::new("ПОВЕРХНОСТИ И ТЕКСТ")
                                            .size(10.0)
                                            .strong()
                                            .color(muted),
                                    );
                                    ui.horizontal(|ui| {
                                        ui.vertical(|ui| {
                                            ui.label(
                                                egui::RichText::new("Фон")
                                                    .small()
                                                    .color(muted),
                                            );
                                            let mut color =
                                                settings.style.background.into_color32();
                                            if egui::color_picker::color_edit_button_srgba(
                                                ui,
                                                &mut color,
                                                egui::color_picker::Alpha::Opaque,
                                            )
                                            .changed()
                                            {
                                                settings.style.background =
                                                    crate::settings::RgbaColor::from_color32(
                                                        color,
                                                    );
                                            }
                                        });
                                        ui.vertical(|ui| {
                                            ui.label(
                                                egui::RichText::new("Панели")
                                                    .small()
                                                    .color(muted),
                                            );
                                            let mut color =
                                                settings.style.panel_bg.into_color32();
                                            if egui::color_picker::color_edit_button_srgba(
                                                ui,
                                                &mut color,
                                                egui::color_picker::Alpha::Opaque,
                                            )
                                            .changed()
                                            {
                                                settings.style.panel_bg =
                                                    crate::settings::RgbaColor::from_color32(
                                                        color,
                                                    );
                                            }
                                        });
                                        ui.vertical(|ui| {
                                            ui.label(
                                                egui::RichText::new("Элементы")
                                                    .small()
                                                    .color(muted),
                                            );
                                            let mut color =
                                                settings.style.element_bg.into_color32();
                                            if egui::color_picker::color_edit_button_srgba(
                                                ui,
                                                &mut color,
                                                egui::color_picker::Alpha::Opaque,
                                            )
                                            .changed()
                                            {
                                                settings.style.element_bg =
                                                    crate::settings::RgbaColor::from_color32(
                                                        color,
                                                    );
                                            }
                                        });
                                        ui.vertical(|ui| {
                                            ui.label(
                                                egui::RichText::new("Текст")
                                                    .small()
                                                    .color(muted),
                                            );
                                            let mut color =
                                                settings.style.text_main.into_color32();
                                            if egui::color_picker::color_edit_button_srgba(
                                                ui,
                                                &mut color,
                                                egui::color_picker::Alpha::Opaque,
                                            )
                                            .changed()
                                            {
                                                settings.style.text_main =
                                                    crate::settings::RgbaColor::from_color32(
                                                        color,
                                                    );
                                            }
                                        });
                                        ui.vertical(|ui| {
                                            ui.label(
                                                egui::RichText::new("Вторичный")
                                                    .small()
                                                    .color(muted),
                                            );
                                            let mut color =
                                                settings.style.text_secondary.into_color32();
                                            if egui::color_picker::color_edit_button_srgba(
                                                ui,
                                                &mut color,
                                                egui::color_picker::Alpha::Opaque,
                                            )
                                            .changed()
                                            {
                                                settings.style.text_secondary =
                                                    crate::settings::RgbaColor::from_color32(
                                                        color,
                                                    );
                                            }
                                        });
                                    });
                                    ui.add_space(10.0);
                                    Self::field_label(ui, "Цвет акцента (HEX)", muted);
                                    if ui
                                        .add(
                                            egui::TextEdit::singleline(accent_hex)
                                                .desired_width(140.0)
                                                .char_limit(7)
                                                .text_color(
                                                    settings.style.text_main.into_color32(),
                                                ),
                                        )
                                        .changed()
                                    {
                                        let hex =
                                            accent_hex.trim().trim_start_matches('#');
                                        if hex.len() == 6 {
                                            if let Ok(value) =
                                                u32::from_str_radix(hex, 16)
                                            {
                                                let color = egui::Color32::from_rgb(
                                                    (value >> 16) as u8,
                                                    (value >> 8) as u8,
                                                    value as u8,
                                                );
                                                settings.style.accent =
                                                    crate::settings::RgbaColor::from_color32(
                                                        color,
                                                    );
                                                settings.style.primary =
                                                    settings.style.accent;
                                            }
                                        }
                                    }
                                    ui.add_space(12.0);
                                    ui.add(
                                        egui::Slider::new(
                                            &mut settings.style.font_size_body,
                                            12.0..=18.0,
                                        )
                                        .text("Размер текста"),
                                    );
                                    ui.add(
                                        egui::Slider::new(
                                            &mut settings.style.radius,
                                            4.0..=16.0,
                                        )
                                        .text("Скругление углов"),
                                    );
                                    ui.add(
                                        egui::Slider::new(
                                            &mut settings.style.density,
                                            0.75..=1.25,
                                        )
                                        .text("Плотность интерфейса"),
                                    );
                                    ui.add(
                                        egui::Slider::new(
                                            &mut settings.style.sidebar_width,
                                            220.0..=360.0,
                                        )
                                        .text("Ширина боковой панели"),
                                    );
                                    ui.add_space(16.0);
                                    Self::settings_heading(
                                        ui,
                                        "Рабочее пространство",
                                        "Показывайте несколько независимых сессий одновременно",
                                        text,
                                        muted,
                                    );
                                    ui.horizontal(|ui| {
                                        icons.label(
                                            ui,
                                            "columns",
                                            18.0,
                                            settings.style.accent.into_color32(),
                                        );
                                        ui.vertical(|ui| {
                                            ui.label(
                                                egui::RichText::new("Панели сессий")
                                                    .color(text),
                                            );
                                            ui.label(
                                                egui::RichText::new(
                                                    "кнопки в заголовке панели делят её пополам, размеры тянутся за разделители",
                                                )
                                                .small()
                                                .color(muted),
                                            );
                                        });
                                    });
                                    ui.horizontal(|ui| {
                                        icons.label(
                                            ui,
                                            "multi-window",
                                            18.0,
                                            settings.style.accent.into_color32(),
                                        );
                                        ui.label(
                                            egui::RichText::new("Мини-чаты").color(text),
                                        );
                                        ui.label(
                                            egui::RichText::new(
                                                "создаются кнопкой в шапке рабочего пространства",
                                            )
                                            .small()
                                            .color(muted),
                                        );
                                    });
                                    ui.add_space(10.0);
                                    Self::field_label(ui, "Настройки панелей", muted);
                                    ui.add(
                                        egui::Slider::new(&mut settings.panel_gap, 0.0..=24.0)
                                            .text("Отступ между панелями"),
                                    );
                                    ui.add(
                                        egui::Slider::new(
                                            &mut settings.panel_min_size,
                                            80.0..=320.0,
                                        )
                                        .text("Минимальный размер панели"),
                                    );
                                    let mut max_panels = settings.max_panels as f32;
                                    if ui
                                        .add(
                                            egui::Slider::new(&mut max_panels, 2.0..=6.0)
                                                .text("Максимум панелей"),
                                        )
                                        .changed()
                                    {
                                        settings.max_panels = max_panels.round() as usize;
                                    }
                                    ui.add_space(8.0);
                                    Self::field_label(ui, "Анимации", muted);
                                    ui.checkbox(
                                        &mut settings.animations_enabled,
                                        "Включить анимации интерфейса",
                                    );
                                    {
                                        let label = match settings.spawn_animation.as_str() {
                                            "slide" => "Сдвиг",
                                            "fade" => "Растворение",
                                            "none" => "Без анимации",
                                            _ => "Выливание",
                                        };
                                        egui::ComboBox::from_id_salt("settings_spawn_anim")
                                            .selected_text(label)
                                            .width(220.0)
                                            .show_ui(ui, |ui| {
                                                for (value, name) in [
                                                    ("pour", "Выливание"),
                                                    ("slide", "Сдвиг"),
                                                    ("fade", "Растворение"),
                                                    ("none", "Без анимации"),
                                                ] {
                                                    ui.selectable_value(
                                                        &mut settings.spawn_animation,
                                                        value.to_string(),
                                                        name,
                                                    );
                                                }
                                            });
                                    }
                                    ui.add(
                                        egui::Slider::new(
                                            &mut settings.animation_speed,
                                            0.4..=2.5,
                                        )
                                        .text("Скорость анимаций"),
                                    );
                                    ui.checkbox(
                                        &mut settings.scale_related_fields,
                                        "Масштабировать связанные поля",
                                    );
                                    Self::field_label(
                                        ui,
                                        "Поведение последующих сообщений",
                                        muted,
                                    );
                                    egui::ComboBox::from_id_salt("settings_subsequent")
                                        .selected_text(&settings.subsequent_messages)
                                        .width(200.0)
                                        .show_ui(ui, |ui| {
                                            ui.selectable_value(
                                                &mut settings.subsequent_messages,
                                                "Написать".into(),
                                                "Написать",
                                            );
                                            ui.selectable_value(
                                                &mut settings.subsequent_messages,
                                                "Завершить".into(),
                                                "Завершить",
                                            );
                                        });
                                }
                                _ => {
                                    Self::settings_heading(
                                        ui,
                                        "Провайдеры моделей",
                                        "OpenAI-совместимые API и локальные серверы",
                                        text,
                                        muted,
                                    );
                                    for provider in &mut settings.providers {
                                        let mut delete_provider = false;
                                        egui::Frame::none()
                                            .fill(settings.style.panel_bg.into_color32())
                                            .rounding(settings.style.radius)
                                            .stroke(egui::Stroke::new(
                                                1.0_f32,
                                                settings
                                                    .style
                                                    .border_subtle
                                                    .into_color32(),
                                            ))
                                            .inner_margin(egui::Margin::same(14.0))
                                            .show(ui, |ui| {
                                                ui.horizontal(|ui| {
                                                    ui.vertical(|ui| {
                                                        ui.label(
                                                            egui::RichText::new(
                                                                if provider.name.is_empty() {
                                                                    "Новый провайдер"
                                                                } else {
                                                                    &provider.name
                                                                },
                                                            )
                                                            .strong()
                                                            .color(text),
                                                        );
                                                        ui.label(
                                                            egui::RichText::new(
                                                                &provider.base_url,
                                                            )
                                                            .small()
                                                            .color(muted),
                                                        );
                                                    });
                                                    ui.with_layout(
                                                        egui::Layout::right_to_left(
                                                            egui::Align::Center,
                                                        ),
                                                        |ui| {
                                                            ui.checkbox(
                                                                &mut provider.enabled,
                                                                "Включён",
                                                            );
                                                        },
                                                    );
                                                });
                                                ui.add_space(10.0);
                                                ui.columns(2, |cols| {
                                                    cols[0].label("Название");
                                                    cols[0].text_edit_singleline(
                                                        &mut provider.name,
                                                    );
                                                    cols[1].label("Модель");
                                                    cols[1].text_edit_singleline(
                                                        &mut provider.model,
                                                    );
                                                });
                                                ui.add_space(8.0);
                                                ui.label("Базовый URL");
                                                ui.text_edit_singleline(
                                                    &mut provider.base_url,
                                                );
                                                ui.add_space(8.0);
                                                ui.label("API-ключ");
                                                ui.add(
                                                    egui::TextEdit::singleline(
                                                        &mut provider.api_key,
                                                    )
                                                    .password(true),
                                                );
                                                ui.add_space(8.0);
                                                ui.horizontal(|ui| {
                                                    if ui.small_button("Использовать").clicked() {
                                                        settings.selected_provider =
                                                            Some(provider.name.clone());
                                                        settings.selected_model =
                                                            provider.model.clone();
                                                    }
                                                    if ui.small_button("Удалить").clicked() {
                                                        delete_provider = true;
                                                    }
                                                });
                                            });
                                        if delete_provider {
                                            provider.name = "__DELETE__".into();
                                        }
                                        ui.add_space(10.0);
                                    }
                                    settings
                                        .providers
                                        .retain(|p| p.name != "__DELETE__");
                                    if icons
                                        .button_with_text(
                                            ui,
                                            "plus",
                                            "Добавить провайдера",
                                            settings.style.text_main.into_color32(),
                                        )
                                        .clicked()
                                    {
                                        settings.providers.push(Default::default());
                                    }
                                    if settings.providers.is_empty() {
                                        ui.label(
                                            egui::RichText::new(
                                                "Пока нет подключённых провайдеров. Добавьте API, чтобы начать общаться с моделью.",
                                            )
                                            .color(muted),
                                        );
                                    }
                                    ui.add_space(18.0);
                                    Self::field_label(ui, "Импорт из OpenCode", muted);
                                    ui.horizontal_wrapped(|ui| {
                                        if ui
                                            .button("Импортировать провайдеров и модели")
                                            .clicked()
                                        {
                                            *import_status = settings.import_opencode();
                                        }
                                        if ui.button("Импортировать скиллы").clicked() {
                                            *import_status =
                                                match settings.import_opencode_skills() {
                                                    Ok(names) => format!(
                                                        "Скиллы импортированы ({}): {}",
                                                        names.len(),
                                                        names.join(", ")
                                                    ),
                                                    Err(e) => e,
                                                };
                                        }
                                        let label = if catalog_loading {
                                            "Скачиваю каталог…"
                                        } else {
                                            "Скачать каталог models.dev"
                                        };
                                        if ui.button(label).clicked() && !catalog_loading {
                                            *start_catalog = true;
                                        }
                                    });
                                    if !import_status.is_empty() {
                                        ui.add_space(6.0);
                                        ui.label(
                                            egui::RichText::new(import_status.as_str())
                                                .small()
                                                .color(muted),
                                        );
                                    }
                                    ui.add_space(18.0);
                                    Self::field_label(
                                        ui,
                                        "Каталог провайдеров — готовые к подключению",
                                        muted,
                                    );
                                    for i in 0..settings.provider_presets.len() {
                                        let (pname, pmodel, purl) = {
                                            let p = &settings.provider_presets[i];
                                            (p.name.clone(), p.model.clone(), p.base_url.clone())
                                        };
                                        ui.horizontal(|ui| {
                                            ui.vertical(|ui| {
                                                ui.label(
                                                    egui::RichText::new(&pname)
                                                        .small()
                                                        .strong()
                                                        .color(text),
                                                );
                                                ui.label(
                                                    egui::RichText::new(format!(
                                                        "{} · {}",
                                                        pmodel, purl
                                                    ))
                                                    .small()
                                                    .color(muted),
                                                );
                                            });
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    if ui.small_button("Добавить").clicked() {
                                                        if settings
                                                            .providers
                                                            .iter()
                                                            .any(|p| p.name == pname)
                                                        {
                                                            *import_status = format!(
                                                                "{} уже добавлен",
                                                                pname
                                                            );
                                                        } else {
                                                            settings.providers.push(
                                                                crate::settings::ProviderConfig {
                                                                    name: pname.clone(),
                                                                    base_url: purl.clone(),
                                                                    api_key: String::new(),
                                                                    model: pmodel.clone(),
                                                                    enabled: true,
                                                                },
                                                            );
                                                            settings.save();
                                                            *import_status = format!(
                                                                "Провайдер {} добавлен — введите API-ключ выше",
                                                                pname
                                                            );
                                                        }
                                                    }
                                                },
                                            );
                                        });
                                        ui.add_space(2.0);
                                    }
                                }
                            }
                            ui.add_space(24.0);
                            if ui
                                .add(
                                    egui::Button::image_and_text(
                                        icons.image(
                                            "save",
                                            16.0,
                                            settings.style.background.into_color32(),
                                        ),
                                        egui::RichText::new("Сохранить настройки")
                                            .color(
                                                settings
                                                    .style
                                                    .background
                                                    .into_color32(),
                                            ),
                                    )
                                    .fill(accent),
                                )
                                .clicked()
                            {
                                settings.save();
                                *saved = true;
                            }
                        });
                },
            );
        });
    }
}

impl eframe::App for ZeroCodeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.icons.is_none() {
            self.icons = Some(IconSet::load(ctx));
        }
        let icons = self.icons.as_ref().expect("icons initialized").clone();
        crate::style::apply_style(ctx, &self.state.settings.style);

        let (new_chat, toggle_sidebar, open_settings) = ctx.input(|i| {
            (
                i.modifiers.ctrl && i.key_pressed(egui::Key::N),
                i.modifiers.ctrl && i.key_pressed(egui::Key::B),
                i.modifiers.ctrl && i.key_pressed(egui::Key::Comma),
            )
        });
        if toggle_sidebar {
            self.sidebar_open = !self.sidebar_open;
        }
        if open_settings {
            self.page = Page::Settings;
        }
        if new_chat {
            self.page = Page::Home;
            let current = self.state.settings.clone();
            self.split_programmatic(&current);
        }

        let settings = self.state.settings.clone();
        // Результат загрузки каталога models.dev (если поток завершился).
        if let Some(rx) = &self.catalog_rx {
            let received = rx.try_recv();
            match received {
                Ok(Ok(presets)) => {
                    let existing: std::collections::HashSet<String> = self
                        .state
                        .settings
                        .provider_presets
                        .iter()
                        .map(|p| p.name.clone())
                        .collect();
                    let mut added = 0usize;
                    for p in presets {
                        if !existing.contains(&p.name) {
                            self.state.settings.provider_presets.push(p);
                            added += 1;
                        }
                    }
                    self.state.settings.save();
                    self.import_status =
                        format!("Каталог models.dev загружен: новых пресетов — {added}");
                    self.catalog_rx = None;
                }
                Ok(Err(e)) => {
                    self.import_status = format!("Не удалось скачать models.dev: {e}");
                    self.catalog_rx = None;
                }
                Err(crossbeam_channel::TryRecvError::Empty) => {}
                Err(crossbeam_channel::TryRecvError::Disconnected) => {
                    self.catalog_rx = None;
                }
            }
        }
        self.topbar(ctx, &settings, &icons);
        self.sidebar(ctx, &settings, &icons);
        self.right_panel(ctx, &settings, &icons);

        let mut settings_saved = false;
        let mut start_catalog = false;
        let active_page = self.page;
        // Fade страницы при переключении (если анимации включены).
        if active_page != self.last_page {
            self.last_page = active_page;
            if self.state.settings.animations_enabled {
                self.page_anim_start = Some(Instant::now());
            }
        }
        let page_opacity = match self.page_anim_start {
            Some(started) if self.state.settings.animations_enabled => {
                let speed = self.state.settings.animation_speed.clamp(0.4, 2.5);
                let p = (started.elapsed().as_secs_f32() / (0.18 / speed)).clamp(0.0, 1.0);
                if p < 1.0 {
                    ctx.request_repaint();
                }
                p
            }
            _ => 1.0,
        };
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(settings.style.background.into_color32()))
            .show(ctx, |ui| {
                ui.set_opacity(page_opacity);
                match active_page {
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
                        &mut self.import_status,
                        &mut start_catalog,
                        self.catalog_rx.is_some(),
                    ),
                }
            });
        if page_opacity >= 1.0 {
            self.page_anim_start = None;
        }
        if settings_saved {
            self.state.settings.save();
            self.state.refresh_llm_client();
        }
        if start_catalog {
            self.start_catalog_download();
        }
        if !self.maximized {
            Self::edge_resize_window(ctx);
        }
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
