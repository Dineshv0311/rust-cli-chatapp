use anyhow::{Context, Result};

pub struct Config {
    pub api_key: String,
    pub model: String,
    pub system_prompt: String,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        dotenvy::dotenv().ok(); // loads .env, ignores if missing

        let api_key = std::env::var("GEMINI_API_KEY")
            .context("GEMINI_API_KEY not set in .env or environment")?;

        Ok(Config {
            api_key,
            model: std::env::var("GEMINI_MODEL")
                .unwrap_or_else(|_| "gemini-1.5-flash".to_string()),
            system_prompt: std::env::var("SYSTEM_PROMPT")
                .unwrap_or_else(|_| "You are a helpful assistant.".to_string()),
        })
    }
}