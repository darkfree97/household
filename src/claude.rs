// Клієнт Claude Messages API через reqwest: офіційного Rust SDK немає
use crate::errors::AppError;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::time::Duration;

const API_URL: &str = "https://api.anthropic.com/v1/messages";
const MODEL: &str = "claude-opus-5-5";

#[derive(Clone)]
pub struct ClaudeClient {
    http: reqwest::Client,
    api_key: Option<String>,
    language: Option<String>,
}

#[derive(Debug, Deserialize)]
struct MessageResponse {
    stop_reason: Option<String>,
    content: Vec<ContentBlock>,
}

#[derive(Debug, Deserialize)]
struct ContentBlock {
    #[serde(rename = "type")]
    kind: String,
    text: Option<String>,
}

impl ClaudeClient {
    // Ключ береться з ANTHROPIC_API_KEY; без нього сервер працює, а AI-ендпоінти повертають 503.
    // Мова відповідей береться з SERVER_LANG (наприклад uk-ua)
    pub fn from_env() -> Self {
        Self {
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(300))
                .build()
                .expect("failed to build HTTP client"),
            api_key: std::env::var("ANTHROPIC_API_KEY")
                .ok()
                .filter(|k| !k.is_empty()),
            language: std::env::var("SERVER_LANG").ok().filter(|l| !l.is_empty()),
        }
    }

    pub fn language(&self) -> Option<&str> {
        self.language.as_deref()
    }

    // Запит, відповідь якого обмежена JSON-схемою і розбирається в T
    pub async fn ask_json<T: DeserializeOwned>(
        &self,
        system: &str,
        prompt: &str,
        schema: Value,
    ) -> Result<T, AppError> {
        let api_key = self.api_key.as_ref().ok_or(AppError::ClaudeNotConfigured)?;

        let body = json!({
            "model": MODEL,
            "max_tokens": 16000,
            "output_config": {
                "effort": "high",
                "format": {"type": "json_schema", "schema": schema},
            },
            // Якщо класифікатор відхилить запит, API сам повторить його на рекомендованій моделі
            "fallbacks": "default",
            "system": system,
            "messages": [{"role": "user", "content": prompt}],
        });

        let response = self
            .http
            .post(API_URL)
            .header("x-api-key", api_key)
            .header("anthropic-version", "2023-06-01")
            .header("anthropic-beta", "server-side-fallback-2026-07-01")
            .json(&body)
            .send()
            .await
            .map_err(|e| AppError::Claude(format!("request failed: {e}")))?;

        let status = response.status();
        if !status.is_success() {
            let text = response.text().await.unwrap_or_default();
            return Err(AppError::Claude(format!("API returned {status}: {text}")));
        }

        let raw = response
            .text()
            .await
            .map_err(|e| AppError::Claude(format!("failed to read response: {e}")))?;
        tracing::debug!(response = %raw, "claude response");
        let message: MessageResponse = serde_json::from_str(&raw)
            .map_err(|e| AppError::Claude(format!("invalid response: {e}")))?;

        match message.stop_reason.as_deref() {
            Some("refusal") => return Err(AppError::Claude("request was declined".into())),
            Some("max_tokens") => return Err(AppError::Claude("response was truncated".into())),
            _ => {}
        }

        // Блоки thinking пропускаємо, JSON приходить у текстовому блоці
        let text = message
            .content
            .iter()
            .filter(|b| b.kind == "text")
            .filter_map(|b| b.text.as_deref())
            .collect::<String>();

        serde_json::from_str(&text)
            .map_err(|e| AppError::Claude(format!("response does not match schema: {e}")))
    }
}
