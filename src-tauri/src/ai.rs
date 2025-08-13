// AI module for OpenAI and Ollama integrations
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct AIConfig {
    pub provider: String,
    pub model: String,
    pub api_key: Option<String>,
    pub base_url: Option<String>,
}

pub enum AIProvider {
    OpenAI,
    Ollama,
}

impl AIProvider {
    pub fn from_string(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "openai" => Some(AIProvider::OpenAI),
            "ollama" => Some(AIProvider::Ollama),
            _ => None,
        }
    }
}