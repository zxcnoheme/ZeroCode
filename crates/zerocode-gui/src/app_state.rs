use crate::llm_client::LLMClient;
use crate::settings::AppSettings;
use crossbeam_channel::{Receiver, Sender};
use std::sync::Arc;
use tokio::sync::Mutex;

/// Сообщение в чате
#[derive(Clone, Debug)]
pub struct ChatMessage {
    pub role: String, // "user" или "assistant"
    pub content: String,
    pub model: Option<String>,
}

/// Состояние UI и приложения
#[derive(Default)]
pub struct AppState {
    pub settings: AppSettings,
    pub settings_open: bool,
    pub active_sidebar_item: String,
    pub current_session: Option<String>,
    pub input_text: String,
    pub streaming: bool,
    pub build_mode: String,
    pub effort_mode: String,
    pub messages: Vec<ChatMessage>,
    pub llm_client: Option<LLMClient>,
    pub stream_rx: Option<Receiver<String>>,
    pub stream_tx: Option<Sender<String>>,
    pub last_error: Option<String>,
}

impl AppState {
    pub fn new() -> Self {
        let mut settings = AppSettings::load();
        // Older saved configs used low-contrast greys; keep UI labels readable.
        if settings.style.text_secondary.r < 190 {
            settings.style.text_secondary.r = 198;
            settings.style.text_secondary.g = 198;
            settings.style.text_secondary.b = 198;
        }
        if settings.style.text_muted.r < 176 {
            settings.style.text_muted.r = 176;
            settings.style.text_muted.g = 176;
            settings.style.text_muted.b = 176;
        }
        let llm_client = Some(LLMClient::new(Arc::new(Mutex::new(settings.clone()))));

        Self {
            settings,
            settings_open: false,
            active_sidebar_item: "Главная".to_string(),
            current_session: Some("ZeroCode".to_string()),
            input_text: String::new(),
            streaming: false,
            build_mode: "Build".to_string(),
            effort_mode: "High".to_string(),
            messages: Vec::new(),
            llm_client,
            stream_rx: None,
            stream_tx: None,
            last_error: None,
        }
    }

    pub fn save_settings(&mut self) {
        self.settings.save();
    }

    pub fn refresh_llm_client(&mut self) {
        self.llm_client = Some(LLMClient::new(Arc::new(Mutex::new(self.settings.clone()))));
    }

    /// Инициализировать каналы для потоковой передачи
    pub fn init_stream_channels(&mut self) {
        let (tx, rx) = crossbeam_channel::unbounded::<String>();
        self.stream_tx = Some(tx);
        self.stream_rx = Some(rx);
    }

    /// Добавить сообщение пользователя
    pub fn add_user_message(&mut self, content: String) {
        self.messages.push(ChatMessage {
            role: "user".to_string(),
            content,
            model: None,
        });
    }

    /// Добавить сообщение ассистента
    pub fn add_assistant_message(&mut self, content: String, model: Option<String>) {
        self.messages.push(ChatMessage {
            role: "assistant".to_string(),
            content,
            model,
        });
    }

    /// Очистить чат
    pub fn clear_chat(&mut self) {
        self.messages.clear();
    }

    /// Получить активного провайдера
    pub fn get_active_provider(&self) -> Option<&crate::settings::ProviderConfig> {
        if let Some(ref name) = self.settings.selected_provider {
            self.settings
                .providers
                .iter()
                .find(|p| p.name == *name && p.enabled)
        } else {
            self.settings.providers.iter().find(|p| p.enabled)
        }
    }

    /// Получить выбранную модель
    pub fn get_selected_model(&self) -> String {
        self.settings.selected_model.clone()
    }
}
