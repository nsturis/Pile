use serde::{Deserialize, Serialize};
use tauri::{command, AppHandle, Manager};
use tauri_plugin_store::StoreExt;
use reqwest;
use serde_json::{json, Value};

#[derive(Debug, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ChatResponse {
    pub message: String,
    pub usage: Option<TokenUsage>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TokenUsage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EmbeddingResponse {
    pub embeddings: Vec<f32>,
}

#[command]
pub async fn get_ai_key(app: AppHandle, provider: String) -> Result<Option<String>, String> {
    let store = app.store("settings.json").map_err(|e| e.to_string())?;
    
    let key = match provider.as_str() {
        "openai" => "openai_api_key",
        "ollama" => "ollama_host",
        _ => return Err("Invalid AI provider".to_string()),
    };
    
    Ok(store.get(key).and_then(|v| v.as_str()).map(|s| s.to_string()))
}

#[command]
pub async fn set_ai_key(
    app: AppHandle,
    provider: String,
    api_key: String,
) -> Result<(), String> {
    let store = app.store("settings.json").map_err(|e| e.to_string())?;
    
    let key = match provider.as_str() {
        "openai" => "openai_api_key",
        "ollama" => "ollama_host",
        _ => return Err("Invalid AI provider".to_string()),
    };
    
    store.set(key, json!(api_key));
    store.save().map_err(|e| e.to_string())?;
    
    Ok(())
}

#[command]
pub async fn ai_chat(
    app: AppHandle,
    provider: String,
    messages: Vec<ChatMessage>,
    model: Option<String>,
) -> Result<ChatResponse, String> {
    let api_key = get_ai_key(app, provider.clone()).await?
        .ok_or_else(|| format!("{} API key not configured", provider))?;
    
    match provider.as_str() {
        "openai" => {
            let client = reqwest::Client::new();
            let model = model.unwrap_or_else(|| "gpt-4o".to_string());
            
            let response = client
                .post("https://api.openai.com/v1/chat/completions")
                .header("Authorization", format!("Bearer {}", api_key))
                .json(&json!({
                    "model": model,
                    "messages": messages,
                    "temperature": 0.7,
                }))
                .send()
                .await
                .map_err(|e| e.to_string())?;
            
            let data: Value = response.json().await.map_err(|e| e.to_string())?;
            
            let message = data["choices"][0]["message"]["content"]
                .as_str()
                .unwrap_or("")
                .to_string();
            
            let usage = if let Some(usage_data) = data.get("usage") {
                Some(TokenUsage {
                    prompt_tokens: usage_data["prompt_tokens"].as_u64().unwrap_or(0) as u32,
                    completion_tokens: usage_data["completion_tokens"].as_u64().unwrap_or(0) as u32,
                    total_tokens: usage_data["total_tokens"].as_u64().unwrap_or(0) as u32,
                })
            } else {
                None
            };
            
            Ok(ChatResponse { message, usage })
        }
        "ollama" => {
            // Implement Ollama API calls
            // This would connect to local Ollama instance
            Err("Ollama integration not yet implemented".to_string())
        }
        _ => Err("Invalid AI provider".to_string()),
    }
}

#[command]
pub async fn ai_embed(
    app: AppHandle,
    provider: String,
    text: String,
    model: Option<String>,
) -> Result<EmbeddingResponse, String> {
    let api_key = get_ai_key(app, provider.clone()).await?
        .ok_or_else(|| format!("{} API key not configured", provider))?;
    
    match provider.as_str() {
        "openai" => {
            let client = reqwest::Client::new();
            let model = model.unwrap_or_else(|| "text-embedding-3-small".to_string());
            
            let response = client
                .post("https://api.openai.com/v1/embeddings")
                .header("Authorization", format!("Bearer {}", api_key))
                .json(&json!({
                    "model": model,
                    "input": text,
                }))
                .send()
                .await
                .map_err(|e| e.to_string())?;
            
            let data: Value = response.json().await.map_err(|e| e.to_string())?;
            
            let embeddings = data["data"][0]["embedding"]
                .as_array()
                .ok_or_else(|| "Invalid embedding response".to_string())?
                .iter()
                .map(|v| v.as_f64().unwrap_or(0.0) as f32)
                .collect();
            
            Ok(EmbeddingResponse { embeddings })
        }
        "ollama" => {
            // Implement Ollama embedding API
            Err("Ollama embeddings not yet implemented".to_string())
        }
        _ => Err("Invalid AI provider".to_string()),
    }
}