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
        // Палитры: тонированная нейтральная шкала (фон -> панель -> элемент -> рамка),
        // три уровня текста и один приглушённый акцент. Значения подобраны по шагам
        // светлоты OKLCH; контраст пар проверяется отдельно.
        let (background, panel, element, border, text, secondary, muted, accent) = match appearance
        {
            "paper" => (
                [243, 241, 234],
                [250, 248, 243],
                [234, 230, 219],
                [217, 210, 191],
                [38, 40, 44],
                [81, 86, 95],
                [96, 100, 108],
                [156, 91, 49],
            ),
            "midnight" => (
                [15, 22, 34],
                [22, 32, 46],
                [31, 44, 62],
                [44, 61, 82],
                [232, 237, 245],
                [174, 188, 210],
                [126, 144, 168],
                [111, 160, 220],
            ),
            "forest" => (
                [16, 26, 20],
                [23, 36, 28],
                [32, 50, 40],
                [46, 68, 54],
                [228, 238, 229],
                [170, 192, 173],
                [127, 151, 132],
                [123, 175, 134],
            ),
            "rose" => (
                [24, 18, 22],
                [32, 26, 30],
                [44, 35, 41],
                [64, 49, 59],
                [241, 230, 235],
                [199, 171, 184],
                [158, 132, 146],
                [211, 147, 169],
            ),
            "sand" => (
                [22, 19, 16],
                [30, 26, 22],
                [42, 36, 30],
                [61, 53, 43],
                [239, 231, 216],
                [201, 187, 163],
                [162, 143, 120],
                [211, 163, 94],
            ),
            "violet" => (
                [20, 17, 24],
                [29, 24, 36],
                [41, 34, 50],
                [60, 49, 73],
                [236, 229, 244],
                [191, 174, 214],
                [154, 135, 181],
                [172, 147, 220],
            ),
            "ocean" => (
                [12, 22, 28],
                [18, 32, 41],
                [27, 46, 57],
                [41, 66, 79],
                [226, 240, 243],
                [172, 200, 209],
                [129, 162, 175],
                [99, 184, 204],
            ),
            "graphite" => (
                [19, 19, 21],
                [27, 27, 29],
                [36, 36, 40],
                [50, 50, 54],
                [233, 233, 234],
                [188, 188, 190],
                [142, 142, 147],
                [210, 139, 95],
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

/// Готовый пресет провайдера: в каталоге можно добавить одной кнопкой.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProviderPreset {
    pub name: String,
    pub base_url: String,
    pub model: String,
    pub hint: String,
}

fn preset(name: &str, base_url: &str, model: &str, hint: &str) -> ProviderPreset {
    ProviderPreset {
        name: name.to_string(),
        base_url: base_url.to_string(),
        model: model.to_string(),
        hint: hint.to_string(),
    }
}

/// Встроенный каталог популярных провайдеров (OpenAI-совместимые API).
pub fn builtin_presets() -> Vec<ProviderPreset> {
    vec![
        preset("OpenAI", "https://api.openai.com/v1", "gpt-4o", "platform.openai.com"),
        preset("Anthropic", "https://api.anthropic.com/v1", "claude-sonnet-4-5", "console.anthropic.com"),
        preset("Google Gemini", "https://generativelanguage.googleapis.com/v1beta/openai", "gemini-2.0-flash", "aistudio.google.com"),
        preset("Groq", "https://api.groq.com/openai/v1", "llama-3.3-70b-versatile", "console.groq.com"),
        preset("OpenRouter", "https://openrouter.ai/api/v1", "openai/gpt-4o", "openrouter.ai"),
        preset("DeepSeek", "https://api.deepseek.com/v1", "deepseek-chat", "platform.deepseek.com"),
        preset("Mistral", "https://api.mistral.ai/v1", "mistral-large-latest", "console.mistral.ai"),
        preset("xAI", "https://api.x.ai/v1", "grok-4", "console.x.ai"),
        preset("Together AI", "https://api.together.xyz/v1", "meta-llama/Llama-3.3-70B-Instruct-Turbo", "together.ai"),
        preset("Fireworks AI", "https://api.fireworks.ai/inference/v1", "accounts/fireworks/models/llama-v3p3-70b-instruct", "fireworks.ai"),
        preset("Cerebras", "https://api.cerebras.ai/v1", "llama-3.3-70b", "cerebras.ai"),
        preset("SambaNova", "https://api.sambanova.ai/v1", "Meta-Llama-3.3-70B-Instruct", "sambanova.ai"),
        preset("Cohere", "https://api.cohere.com/compatibility/v1", "command-a-03-2025", "dashboard.cohere.com"),
        preset("NVIDIA NIM", "https://integrate.api.nvidia.com/v1", "meta/llama-3.3-70b-instruct", "build.nvidia.com"),
        preset("Perplexity", "https://api.perplexity.ai", "sonar", "perplexity.ai/settings/api"),
        preset("Moonshot (Kimi)", "https://api.moonshot.ai/v1", "kimi-k2", "platform.moonshot.ai"),
        preset("Zhipu GLM", "https://open.bigmodel.cn/api/paas/v4", "glm-4.5", "open.bigmodel.cn"),
        preset("Qwen (DashScope)", "https://dashscope-intl.aliyuncs.com/compatible-mode/v1", "qwen-max", "modelstudio.console.aliyun.com"),
        preset("GitHub Models", "https://models.github.ai/inference", "openai/gpt-4o", "github.com/settings/tokens"),
        preset("Hugging Face", "https://router.huggingface.co/v1", "meta-llama/Llama-3.1-8B-Instruct", "huggingface.co/settings/tokens"),
        preset("Azure OpenAI", "https://YOUR_RESOURCE.openai.azure.com/openai/deployments/YOUR_DEPLOYMENT/chat/completions?api-version=2024-02-01", "gpt-4o", "замените YOUR_RESOURCE и YOUR_DEPLOYMENT; нужен resource key"),
        preset("Amazon Bedrock", "https://bedrock-runtime.us-east-1.amazonaws.com", "anthropic.claude-sonnet-4-5", "нужны AWS-ключи; регион задаётся в URL"),
        preset("Ollama (локально)", "http://localhost:11434/v1", "llama3.1", "ollama serve; ключ не нужен"),
        preset("LM Studio (локально)", "http://localhost:1234/v1", "local-model", "включите локальный сервер в LM Studio"),
        preset("llama.cpp (локально)", "http://localhost:8080/v1", "local-model", "llama-server; ключ не нужен"),
    ]
}

/// Базовый URL по имени пакета провайдера из opencode.json (AI SDK).
fn npm_base_url(npm: &str) -> Option<&'static str> {
    Some(match npm {
        "@ai-sdk/openai" => "https://api.openai.com/v1",
        "@ai-sdk/anthropic" => "https://api.anthropic.com/v1",
        "@ai-sdk/google" => "https://generativelanguage.googleapis.com/v1beta/openai",
        "@ai-sdk/groq" => "https://api.groq.com/openai/v1",
        "@ai-sdk/mistral" => "https://api.mistral.ai/v1",
        "@ai-sdk/deepseek" => "https://api.deepseek.com/v1",
        "@ai-sdk/xai" => "https://api.x.ai/v1",
        "@ai-sdk/openrouter" => "https://openrouter.ai/api/v1",
        "@ai-sdk/cohere" => "https://api.cohere.com/compatibility/v1",
        "@ai-sdk/amazon-bedrock" => "https://bedrock-runtime.us-east-1.amazonaws.com",
        "@ai-sdk/azure" => "https://YOUR_RESOURCE.openai.azure.com/openai/deployments/YOUR_DEPLOYMENT/chat/completions?api-version=2024-02-01",
        _ => return None,
    })
}

/// Пути, где OpenCode хранит конфиг на этой машине.
pub fn opencode_config_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Some(home) = dirs::home_dir() {
        paths.push(home.join(".config/opencode/opencode.json"));
        paths.push(home.join(".opencode/opencode.json"));
    }
    if let Some(appdata) = std::env::var_os("APPDATA") {
        paths.push(PathBuf::from(appdata).join("opencode/opencode.json"));
    }
    if let Ok(cwd) = std::env::current_dir() {
        paths.push(cwd.join(".opencode/opencode.json"));
        paths.push(cwd.join("opencode.json"));
    }
    paths
}

/// Папки скиллов OpenCode, которые можно импортировать в ZeroCode.
pub fn opencode_skills_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(home) = dirs::home_dir() {
        dirs.push(home.join(".config/opencode/skills"));
        dirs.push(home.join(".opencode/skills"));
    }
    if let Some(appdata) = std::env::var_os("APPDATA") {
        dirs.push(PathBuf::from(appdata).join("opencode/skills"));
    }
    if let Ok(cwd) = std::env::current_dir() {
        dirs.push(cwd.join(".opencode/skills"));
    }
    dirs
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
    pub provider_presets: Vec<ProviderPreset>,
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
            provider_presets: builtin_presets(),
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

    /// Импорт провайдеров и моделей из opencode.json (OpenCode).
    /// Возвращает человекочитаемый отчёт.
    pub fn import_opencode(&mut self) -> String {
        let mut tried: Vec<String> = Vec::new();
        for path in opencode_config_paths() {
            tried.push(path.display().to_string());
            let Ok(data) = fs::read_to_string(&path) else {
                continue;
            };
            let Ok(doc): Result<serde_json::Value, _> = serde_json::from_str(&data) else {
                return format!("{}: не удалось разобрать JSON", path.display());
            };
            let Some(providers) = doc.get("provider").and_then(|p| p.as_object()) else {
                return format!("{}: нет секции provider", path.display());
            };
            let mut added: Vec<String> = Vec::new();
            let mut model_total = 0usize;
            for (key, pdata) in providers {
                let models: Vec<String> = pdata
                    .get("models")
                    .and_then(|m| m.as_object())
                    .map(|m| {
                        let mut ids: Vec<String> = m.keys().cloned().collect();
                        ids.sort();
                        ids
                    })
                    .unwrap_or_default();
                model_total += models.len();
                let name = pdata
                    .get("name")
                    .and_then(|n| n.as_str())
                    .unwrap_or(key)
                    .to_string();
                if self.providers.iter().any(|p| p.name == name) {
                    continue;
                }
                let options = pdata.get("options");
                let base_url = options
                    .and_then(|o| o.get("baseURL"))
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
                    .or_else(|| {
                        pdata
                            .get("npm")
                            .and_then(|n| n.as_str())
                            .and_then(npm_base_url)
                            .map(|s| s.to_string())
                    })
                    .unwrap_or_default();
                let api_key = options
                    .and_then(|o| o.get("apiKey"))
                    .and_then(|v| v.as_str())
                    .filter(|k| !k.trim_start().starts_with('{'))
                    .unwrap_or_default()
                    .to_string();
                let model = models.first().cloned().unwrap_or_default();
                self.providers.push(ProviderConfig {
                    name: name.clone(),
                    base_url,
                    api_key,
                    model,
                    enabled: true,
                });
                added.push(name);
            }
            self.save();
            if added.is_empty() {
                return format!(
                    "{}: провайдеры уже есть в ZeroCode (моделей у OpenCode: {})",
                    path.display(),
                    model_total
                );
            }
            return format!(
                "Импортировано {} провайдеров (моделей в конфиге: {}). Для каждого взята первая модель — остальные можно сменить вручную.",
                added.len(),
                model_total
            );
        }
        format!(
            "opencode.json не найден. Проверенные пути: {}",
            tried.join("; ")
        )
    }

    /// Импорт скиллов OpenCode в %APPDATA%\\zerocode\\skills.
    /// Возвращает имена импортированных скиллов.
    pub fn import_opencode_skills(&self) -> Result<Vec<String>, String> {
        let dest_root = Self::config_path()
            .parent()
            .map(|p| p.join("skills"))
            .ok_or("нет папки конфига")?;
        let mut imported: Vec<String> = Vec::new();
        for src_dir in opencode_skills_dirs() {
            let Ok(entries) = fs::read_dir(&src_dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.is_dir() {
                    continue;
                }
                let skill_md = path.join("SKILL.md");
                if !skill_md.is_file() {
                    continue;
                }
                let dir_name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                let mut human_name = dir_name.clone();
                if let Ok(text) = fs::read_to_string(&skill_md) {
                    for line in text.lines().take(20) {
                        if let Some(rest) = line.trim().strip_prefix("name:") {
                            let n = rest.trim().trim_matches('"').trim();
                            if !n.is_empty() {
                                human_name = n.to_string();
                            }
                            break;
                        }
                    }
                }
                let dest = dest_root.join(&dir_name);
                if dest.exists() {
                    continue;
                }
                if copy_dir_all(&path, &dest).is_ok() && !imported.contains(&human_name) {
                    imported.push(human_name);
                }
            }
        }
        if imported.is_empty() {
            Err("Скиллы OpenCode не найдены (искали в ~/.config/opencode/skills)".to_string())
        } else {
            Ok(imported)
        }
    }
}

fn copy_dir_all(src: &std::path::Path, dst: &std::path::Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if from.is_dir() {
            copy_dir_all(&from, &to)?;
        } else {
            fs::copy(&from, &to)?;
        }
    }
    Ok(())
}
