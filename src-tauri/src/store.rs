// Store module for settings persistence
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use serde_json::Value;

#[derive(Debug, Serialize, Deserialize)]
pub struct AppSettings {
    pub theme: String,
    pub font_size: u32,
    pub auto_save: bool,
    pub ai_provider: Option<String>,
    pub custom_settings: HashMap<String, Value>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: "system".to_string(),
            font_size: 14,
            auto_save: true,
            ai_provider: None,
            custom_settings: HashMap::new(),
        }
    }
}