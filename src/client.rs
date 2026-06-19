use anyhow::{anyhow, Result};
use reqwest::Client;
use crate::models::{Content, GeminiRequest, GeminiResponse, Part};
use crate::session::Session;

const BASE_URL: &str = "https://generativelanguage.googleapis.com/v1beta/models";

pub struct GeminiClient {
    http: Client,
    api_key: String,
    model: String,
}

impl GeminiClient {
    pub fn new(api_key: String, model: String) -> Self {
        Self {
            http: Client::new(),
            api_key,
            model,
        }
    }

    pub async fn chat(&self, session: &Session) -> Result<String> {
        let url = format!(
            "{}/{}:generateContent?key={}",
            BASE_URL, self.model, self.api_key
        );

        let system_instruction = Content {
            role: "user".to_string(), // Gemini uses "user" role for system instructions
            parts: vec![Part { text: session.system_prompt.clone() }],
        };

        let body = GeminiRequest {
            contents: session.history.clone(),
            system_instruction: Some(system_instruction),
        };

        let res = self
            .http
            .post(&url)
            .json(&body)
            .send()
            .await?;

        if !res.status().is_success() {
            let status = res.status();
            let text = res.text().await.unwrap_or_default();
            return Err(anyhow!("API error {status}: {text}"));
        }

        let parsed: GeminiResponse = res.json().await?;

        parsed
            .candidates
            .into_iter()
            .next()
            .and_then(|c| c.content.parts.into_iter().next())
            .map(|p| p.text)
            .ok_or_else(|| anyhow!("Empty response from Gemini"))
    }
}