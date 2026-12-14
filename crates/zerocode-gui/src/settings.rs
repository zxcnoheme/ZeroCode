use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// Цвет в формате RGBA (для сериализации)
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RgbaColor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl RgbaColor {
    pub fn into_color32(&self) -> eframe::egui::Color32 {
        eframe::egui::Color32::from_rgb(self.r, self.g, self.b)
    }

    pub fn from_color32(c: eframe::egui::Color32) -> Self {
        let (r, g, b, _a) = c.to_tuple();
        Self { r, g, b, a: _a }
    }
}

impl From<RgbaColor> for eframe::egui::Color32 {
    fn from(c: RgbaColor) -> Self {
        Self::from_rgb(c.r, c.g, c.b)
    }
}

/// Глобальные стили (как в подробном описании пользователя)
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct GlobalStyle {
    pub background: RgbaColor,
    pub text_main: RgbaColor,
    pub text_secondary: RgbaColor,
    pub text_muted: RgbaColor,
    pub panel_bg: RgbaColor,
    pub element_bg: RgbaColor,
    pub border: RgbaColor,
    pub border_active: RgbaColor,
    pub border_subtle: RgbaColor,
    pub primary: RgbaColor,
    pub secondary: RgbaColor,
    pub accent: RgbaColor,
    pub error: RgbaColor,
    pub success: RgbaColor,
    pub warning: RgbaColor,
    pub font_size_body: f32,
    pub font_size_small: f32,
    pub font_size_heading: f32,
    pub radius: f32,
    pub density: f32,
    pub top_panel_height: f32,
    pub sidebar_width: f32,
    pub max_content_width: f32,
}

impl Default for GlobalStyle {
    fn default() -> Self {
        Self {
            background: RgbaColor {
                r: 18,
                g: 18,
                b: 18,
                a: 255,
            },
            text_main: RgbaColor {
                r: 224,
                g: 224,
                b: 224,
                a: 255,
            },
            text_secondary: RgbaColor {
                r: 198,
                g: 198,
                b: 198,
                a: 255,
            },
            text_muted: RgbaColor {
                r: 176,
                g: 176,
                b: 176,
                a: 255,
            },
            panel_bg: RgbaColor {
                r: 24,
                g: 24,
                b: 24,
                a: 255,
            },
            element_bg: RgbaColor {
                r: 30,
                g: 30,
                b: 30,
                a: 255,
            },
            border: RgbaColor {
                r: 36,
                g: 36,
                b: 36,
                a: 255,
            },
            border_active: RgbaColor {
                r: 54,
                g: 54,
                b: 54,
                a: 255,
            },
            border_subtle: RgbaColor {
                r: 36,
                g: 36,
                b: 36,
                a: 255,
            },
            primary: RgbaColor {
                r: 250,
                g: 178,
                b: 131,
                a: 255,
            },
            secondary: RgbaColor {
                r: 92,
                g: 156,
                b: 245,
                a: 255,
            },
            accent: RgbaColor {
                r: 227,
                g: 164,
                b: 125,
                a: 255,
            },
            error: RgbaColor {
                r: 224,
                g: 108,
                b: 117,
                a: 255,
            },
            success: RgbaColor {
                r: 127,
                g: 216,
                b: 143,
                a: 255,
            },
            warning: RgbaColor {
                r: 245,
                g: 167,
                b: 66,
                a: 255,
            },
            font_size_body: 13.0,
            font_size_small: 11.0,
            font_size_heading: 18.0,
            radius: 6.0,
            density: 1.0,
            top_panel_height: 32.0,
            sidebar_width: 260.0,
            max_content_width: 760.0,
        }
    }
}

impl GlobalStyle {
    pub fn apply_appearance(&mut self, appearance: &str) {
        let (background, panel, element, border, text, secondary, muted, accent) = match appearance
        {
            "paper" => (
                [242, 240, 235],
                [250, 248, 243],
                [232, 229, 221],
                [213, 208, 197],
                [37, 39, 42],
                [76, 79, 83],
                [104, 106, 109],
                [159, 91, 57],
            ),
            "midnight" => (
                [15, 20, 34],
                [20, 27, 43],
                [28, 37, 57],
                [42, 53, 76],
                [226, 232, 244],
                [190, 200, 220],
                [145, 158, 183],
                [130, 158, 235],
            ),
            "forest" => (
                [17, 24, 21],
                [22, 31, 27],
                [30, 41, 35],
                [46, 61, 52],
                [226, 235, 228],
                [192, 207, 195],
                [150, 172, 155],
                [134, 189, 145],
            ),
            "rose" => (
                [29, 22, 25],
                [37, 28, 32],
                [49, 37, 41],
                [67, 50, 56],
                [241, 228, 232],
                [211, 191, 198],
                [172, 151, 159],
                [224, 144, 169],
            ),
            "sand" => (
                [36, 31, 25],
                [45, 38, 30],
                [57, 48, 37],
                [78, 65, 48],
                [240, 231, 214],
                [212, 197, 170],
                [176, 158, 128],
                [218, 171, 105],
            ),
            "violet" => (
                [25, 21, 32],
                [33, 28, 42],
                [45, 38, 56],
                [63, 52, 79],
                [235, 228, 244],
                [207, 194, 222],
                [168, 153, 185],
                [184, 151, 220],
            ),
            "ocean" => (
                [18, 28, 33],
                [23, 37, 43],
                [31, 49, 57],
                [45, 68, 76],
                [225, 238, 239],
                [190, 214, 218],
                [146, 178, 184],
                [100, 187, 194],
            ),
            "graphite" => (
                [18, 18, 18],
                [24, 24, 24],
                [30, 30, 30],
                [43, 43, 43],
                [224, 224, 224],
                [198, 198, 198],
                [176, 176, 176],
                [227, 164, 125],
            ),
            _ => return,
        };
        self.background = color(background);
        self.panel_bg = color(panel);
        self.element_bg = color(element);
        self.border = color(border);
        self.border_subtle = color(border);
        self.text_main = color(text);
        self.text_secondary = color(secondary);
        self.text_muted = color(muted);
        self.primary = color(accent);
        self.accent = color(accent);
        self.border_active = color([
            accent[0].saturating_add(22),
            accent[1].saturating_add(22),
            accent[2].saturating_add(22),
        ]);
    }

    pub fn sync_appearance(&mut self, appearance: &str) {
        self.apply_appearance(appearance);
        self.background = RgbaColor::from_color32(self.background.into_color32());
    }
}

fn color(rgb: [u8; 3]) -> RgbaColor {
    RgbaColor {
        r: rgb[0],
        g: rgb[1],
        b: rgb[2],
        a: 255,
    }
}

/// Провайдер LLM (как в Opencode)
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProviderConfig {
    pub name: String,
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    pub enabled: bool,
}

impl Default for ProviderConfig {
    fn default() -> Self {
        Self {
            name: "OpenAI-совместимый".to_string(),
            base_url: "https://api.openai.com/v1".to_string(),
            api_key: String::new(),
            model: "gpt-4o".to_string(),
            enabled: true,
        }
    }
}

/// Настройки приложения (как в Opencode Preferences)
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub style: GlobalStyle,
    pub language: String,
    pub theme: String,
    pub appearance: String,
    pub split_count: usize,
    pub floating_chat_count: usize,
    pub default_environment: String,
    pub auto_accept_decisions: bool,
    pub agent_in_editor: bool,
    pub subsequent_messages: String,
    pub keep_side_panel: bool,
    pub scale_related_fields: bool,
    pub spell_check: bool,
    // Рабочие зоны (панели)
    pub panel_gap: f32,
    pub panel_min_size: f32,
    pub max_panels: usize,
    pub animations_enabled: bool,
    pub spawn_animation: String,
    pub animation_speed: f32,
    pub providers: Vec<ProviderConfig>,
    pub selected_provider: Option<String>,
    pub selected_model: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            style: GlobalStyle::default(),
            language: "Русский".to_string(),
            theme: "dark".to_string(),
            appearance: "graphite".to_string(),
            split_count: 1,
            floating_chat_count: 0,
            default_environment: "Последнее использование в проекте".to_string(),
            auto_accept_decisions: false,
            agent_in_editor: false,
            subsequent_messages: "Написать".to_string(),
            keep_side_panel: false,
            scale_related_fields: false,
            spell_check: true,
            panel_gap: 10.0,
            panel_min_size: 140.0,
            max_panels: 4,
            animations_enabled: true,
            spawn_animation: "pour".to_string(),
            animation_speed: 1.0,
            providers: vec![],
            selected_provider: None,
            selected_model: "Kilo Gateway / NVIDIA: Nemotron 3.5 Super VL (free)".to_string(),
        }
    }
}

impl AppSettings {
    /// Путь к файлу настроек
    pub fn config_path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| std::env::temp_dir())
            .join("zerocode")
            .join("settings.json")
    }

    /// Загрузить настройки из файла
    pub fn load() -> Self {
        let path = Self::config_path();
        if let Ok(data) = fs::read_to_string(&path) {
            serde_json::from_str(&data).unwrap_or_default()
        } else {
            Self::default()
        }
    }

    /// Сохранить настройки в файл
    pub fn save(&self) {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(&path, json);
        }
    }
}
