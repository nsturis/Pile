use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::command;
use gray_matter::Matter;
use gray_matter::engine::YAML;
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize)]
pub struct FrontmatterResult {
    pub content: String,
    pub data: HashMap<String, Value>,
    pub excerpt: Option<String>,
}

#[command]
pub async fn parse_frontmatter(text: String) -> Result<FrontmatterResult, String> {
    let matter = Matter::<YAML>::new();
    let result = matter.parse(&text);
    
    Ok(FrontmatterResult {
        content: result.content,
        data: result.data.map(|d| {
            // Convert the parsed data to a HashMap
            serde_json::from_value::<HashMap<String, Value>>(
                serde_json::to_value(d).unwrap_or_default()
            ).unwrap_or_default()
        }).unwrap_or_default(),
        excerpt: result.excerpt,
    })
}

#[command]
pub async fn stringify_frontmatter(
    content: String,
    data: HashMap<String, Value>,
) -> Result<String, String> {
    if data.is_empty() {
        return Ok(content);
    }
    
    // Convert HashMap to YAML frontmatter
    let yaml = serde_yaml::to_string(&data)
        .map_err(|e| e.to_string())?;
    
    Ok(format!("---\n{}---\n{}", yaml, content))
}

#[command]
pub async fn get_platform() -> Result<String, String> {
    #[cfg(target_os = "macos")]
    return Ok("darwin".to_string());
    
    #[cfg(target_os = "windows")]
    return Ok("win32".to_string());
    
    #[cfg(target_os = "linux")]
    return Ok("linux".to_string());
    
    #[cfg(target_os = "ios")]
    return Ok("ios".to_string());
    
    #[cfg(target_os = "android")]
    return Ok("android".to_string());
}

#[command]
pub async fn open_folder(path: String) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    
    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    
    Ok(())
}

#[command]
pub async fn get_app_version() -> Result<String, String> {
    Ok(env!("CARGO_PKG_VERSION").to_string())
}