use crate::settings::{AppSettings, ProviderConfig};
use futures_util::StreamExt;
use std::sync::Arc;
use tokio::sync::Mutex;

/// Сообщение для отправки в LLM
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

/// Запрос к LLM API
#[derive(Clone, Debug, serde::Serialize)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    pub temperature: f32,
    pub stream: bool,
}

/// Ответ от LLM API
#[derive(Clone, Debug, serde::Deserialize)]
pub struct ChatResponse {
    pub choices: Vec<Choice>,
}

#[derive(Clone, Debug, serde::Deserialize)]
pub struct Choice {
    pub message: ChatMessage,
}

/// Чанк потокового ответа (SSE)
#[derive(Clone, Debug, serde::Deserialize)]
pub struct StreamChunk {
    pub choices: Vec<StreamChoice>,
}

#[derive(Clone, Debug, serde::Deserialize)]
pub struct StreamChoice {
    pub delta: StreamDelta,
}

#[derive(Clone, Debug, serde::Deserialize)]
pub struct StreamDelta {
    pub content: Option<String>,
}

/// Ошибка LLM клиента
#[derive(Debug)]
pub enum LLMError {
    Reqwest(reqwest::Error),
    Serde(serde_json::Error),
    NoProvider,
    StreamEnded,
    Cancelled,
    Io(std::io::Error),
}

impl std::fmt::Display for LLMError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LLMError::Reqwest(e) => write!(f, "HTTP error: {}", e),
            LLMError::Serde(e) => write!(f, "JSON error: {}", e),
            LLMError::NoProvider => write!(f, "No LLM provider configured"),
            LLMError::StreamEnded => write!(f, "Stream ended"),
            LLMError::Cancelled => write!(f, "Stream cancelled"),
            LLMError::Io(e) => write!(f, "IO error: {}", e),
        }
    }
}

impl From<reqwest::Error> for LLMError {
    fn from(e: reqwest::Error) -> Self {
        LLMError::Reqwest(e)
    }
}

impl From<serde_json::Error> for LLMError {
    fn from(e: serde_json::Error) -> Self {
        LLMError::Serde(e)
    }
}

impl From<std::io::Error> for LLMError {
    fn from(e: std::io::Error) -> Self {
        LLMError::Io(e)
    }
}

/// Получить активного провайдера из настроек (свободная функция для использования в потоках)
fn get_active_provider_from_settings(settings: &AppSettings) -> Option<&ProviderConfig> {
    if let Some(ref name) = settings.selected_provider {
        settings
            .providers
            .iter()
            .find(|p| p.name == *name && p.enabled)
    } else {
        settings.providers.iter().find(|p| p.enabled)
    }
}

/// Основной LLM клиент
#[derive(Clone)]
pub struct LLMClient {
    client: reqwest::Client,
    settings: Arc<Mutex<AppSettings>>,
}

impl LLMClient {
    pub fn new(settings: Arc<Mutex<AppSettings>>) -> Self {
        Self {
            client: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(120))
                .build()
                .unwrap(),
            settings,
        }
    }

    /// Получить активного провайдера из настроек
    fn get_active_provider<'a>(&'a self, settings: &'a AppSettings) -> Option<&'a ProviderConfig> {
        get_active_provider_from_settings(settings)
    }

    /// Отправить обычное (не потоковое) сообщение
    pub async fn send_message(&self, messages: Vec<ChatMessage>) -> Result<String, LLMError> {
        let settings = self.settings.lock().await;
        let provider = match self.get_active_provider(&settings) {
            Some(p) => p.clone(),
            None => return Err(LLMError::NoProvider),
        };
        let model = settings.selected_model.clone();
        drop(settings);

        let url = format!(
            "{}/chat/completions",
            provider.base_url.trim_end_matches('/')
        );

        let request = ChatRequest {
            model,
            messages,
            temperature: 0.7,
            stream: false,
        };

        let resp = self
            .client
            .post(&url)
            .bearer_auth(&provider.api_key)
            .json(&request)
            .send()
            .await?
            .error_for_status()?;

        let chat_response: ChatResponse = resp.json().await?;
        Ok(chat_response
            .choices
            .first()
            .map(|c| c.message.content.clone())
            .unwrap_or_default())
    }

    /// Отправить сообщение с потоковым ответом (SSE)
    /// callback вызывается для каждого полученного фрагмента текста
    pub async fn send_message_stream<F>(
        &self,
        messages: Vec<ChatMessage>,
        mut callback: F,
    ) -> Result<(), LLMError>
    where
        F: FnMut(String) + Send + 'static,
    {
        let settings = self.settings.lock().await;
        let provider = match self.get_active_provider(&settings) {
            Some(p) => p.clone(),
            None => return Err(LLMError::NoProvider),
        };
        let model = settings.selected_model.clone();
        drop(settings);

        let url = format!(
            "{}/chat/completions",
            provider.base_url.trim_end_matches('/')
        );

        let request = ChatRequest {
            model,
            messages,
            temperature: 0.7,
            stream: true,
        };

        let resp = self
            .client
            .post(&url)
            .bearer_auth(&provider.api_key)
            .json(&request)
            .send()
            .await?
            .error_for_status()?;

        // Читаем поток байт и ищем SSE сообщения (data: ...)
        let mut stream = resp.bytes_stream();
        let mut buffer = String::new();

        while let Some(chunk) = stream.next().await {
            let bytes = chunk?;
            let text = String::from_utf8_lossy(&bytes);
            buffer.push_str(&text);

            // Обрабатываем все完整ные строки в буфере
            while let Some(pos) = buffer.find('\n') {
                let line = buffer[..pos].trim().to_string();
                buffer.drain(..=pos);

                if line.starts_with("data: ") {
                    let data = &line[6..];
                    if data == "[DONE]" {
                        return Ok(());
                    }
                    if let Ok(chunk) = serde_json::from_str::<StreamChunk>(data) {
                        if let Some(choice) = chunk.choices.first() {
                            if let Some(content) = &choice.delta.content {
                                callback(content.clone());
                            }
                        }
                    }
                }
            }
        }

        Ok(())
    }

    /// Запустить потоковую отправку в фоновой задаче с каналом
    pub fn start_streaming(
        &self,
        messages: Vec<ChatMessage>,
        tx: crossbeam_channel::Sender<String>,
    ) {
        let client = self.client.clone();
        let settings = self.settings.clone();

        std::thread::spawn(move || {
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async move {
                let settings_guard = settings.lock().await;
                let provider = match get_active_provider_from_settings(&settings_guard) {
                    Some(p) => p.clone(),
                    None => {
                        let _ = tx.send("[ERROR: No provider configured]".to_string());
                        return;
                    }
                };
                let model = provider.model.clone();
                drop(settings_guard);

                let url = format!(
                    "{}/chat/completions",
                    provider.base_url.trim_end_matches('/')
                );

                let request = ChatRequest {
                    model,
                    messages,
                    temperature: 0.7,
                    stream: true,
                };

                let resp = match client
                    .post(&url)
                    .bearer_auth(&provider.api_key)
                    .json(&request)
                    .send()
                    .await
                {
                    Ok(r) => match r.error_for_status() {
                        Ok(r) => r,
                        Err(e) => {
                            let _ = tx.send(format!("[ERROR: {}]", e));
                            return;
                        }
                    },
                    Err(e) => {
                        let _ = tx.send(format!("[ERROR: {}]", e));
                        return;
                    }
                };

                let mut stream = resp.bytes_stream();
                let mut buffer = String::new();

                while let Some(chunk) = stream.next().await {
                    match chunk {
                        Ok(bytes) => {
                            let text = String::from_utf8_lossy(&bytes);
                            buffer.push_str(&text);

                            while let Some(pos) = buffer.find('\n') {
                                let line = buffer[..pos].trim().to_string();
                                buffer.drain(..=pos);

                                if line.starts_with("data: ") {
                                    let data = &line[6..];
                                    if data == "[DONE]" {
                                        let _ = tx.send(String::new());
                                        return;
                                    }
                                    if let Ok(chunk) = serde_json::from_str::<StreamChunk>(data) {
                                        if let Some(choice) = chunk.choices.first() {
                                            if let Some(content) = &choice.delta.content {
                                                let _ = tx.send(content.clone());
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        Err(e) => {
                            let _ = tx.send(format!("[ERROR: {}]", e));
                            return;
                        }
                    }
                }
                let _ = tx.send(String::new());
            });
        });
    }
}
