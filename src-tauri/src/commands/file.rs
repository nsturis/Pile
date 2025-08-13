use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use tauri::command;
use chrono::{DateTime, Utc};
use gray_matter::Matter;
use gray_matter::engine::YAML;

#[derive(Debug, Serialize, Deserialize)]
pub struct FileInfo {
    pub path: String,
    pub name: String,
    pub content: Option<String>,
    pub modified: i64,
    pub created: i64,
    pub size: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FileMetadata {
    pub title: Option<String>,
    pub date: Option<String>,
    pub tags: Option<Vec<String>>,
    pub pinned: Option<bool>,
}

#[command]
pub async fn get_files(directory: String) -> Result<Vec<FileInfo>, String> {
    let path = Path::new(&directory);
    
    if !path.exists() {
        return Err(format!("Directory does not exist: {}", directory));
    }

    let mut files = Vec::new();
    
    for entry in fs::read_dir(path).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        
        if path.extension().and_then(|s| s.to_str()) == Some("md") {
            let metadata = fs::metadata(&path).map_err(|e| e.to_string())?;
            
            files.push(FileInfo {
                path: path.to_string_lossy().to_string(),
                name: path.file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("")
                    .to_string(),
                content: None,
                modified: metadata.modified()
                    .map_err(|e| e.to_string())?
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_err(|e| e.to_string())?
                    .as_secs() as i64,
                created: metadata.created()
                    .map_err(|e| e.to_string())?
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_err(|e| e.to_string())?
                    .as_secs() as i64,
                size: metadata.len(),
            });
        }
    }
    
    // Sort by modified date, newest first
    files.sort_by(|a, b| b.modified.cmp(&a.modified));
    
    Ok(files)
}

#[command]
pub async fn get_file(file_path: String) -> Result<FileInfo, String> {
    let path = Path::new(&file_path);
    
    if !path.exists() {
        return Err(format!("File does not exist: {}", file_path));
    }
    
    let content = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let metadata = fs::metadata(path).map_err(|e| e.to_string())?;
    
    Ok(FileInfo {
        path: file_path.clone(),
        name: path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string(),
        content: Some(content),
        modified: metadata.modified()
            .map_err(|e| e.to_string())?
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_secs() as i64,
        created: metadata.created()
            .map_err(|e| e.to_string())?
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_secs() as i64,
        size: metadata.len(),
    })
}

#[command]
pub async fn save_file(file_path: String, content: String) -> Result<(), String> {
    let path = Path::new(&file_path);
    
    // Create parent directory if it doesn't exist
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    
    fs::write(path, content).map_err(|e| e.to_string())?;
    
    Ok(())
}

#[command]
pub async fn open_file(file_path: String) -> Result<String, String> {
    let path = Path::new(&file_path);
    
    if !path.exists() {
        return Err(format!("File does not exist: {}", file_path));
    }
    
    let content = fs::read_to_string(path).map_err(|e| e.to_string())?;
    Ok(content)
}

#[command]
pub async fn delete_file(file_path: String) -> Result<(), String> {
    let path = Path::new(&file_path);
    
    if !path.exists() {
        return Err(format!("File does not exist: {}", file_path));
    }
    
    fs::remove_file(path).map_err(|e| e.to_string())?;
    
    Ok(())
}

#[command]
pub async fn rename_file(old_path: String, new_path: String) -> Result<(), String> {
    let old = Path::new(&old_path);
    let new = Path::new(&new_path);
    
    if !old.exists() {
        return Err(format!("File does not exist: {}", old_path));
    }
    
    fs::rename(old, new).map_err(|e| e.to_string())?;
    
    Ok(())
}

#[command]
pub async fn get_home_dir() -> Result<String, String> {
    match dirs::home_dir() {
        Some(path) => Ok(path.to_string_lossy().to_string()),
        None => Err("Could not determine home directory".to_string()),
    }
}

#[command]
pub async fn ensure_piles_directory() -> Result<String, String> {
    let home = dirs::home_dir()
        .ok_or_else(|| "Could not determine home directory".to_string())?;
    
    let piles_path = home.join("Piles");
    
    if !piles_path.exists() {
        fs::create_dir_all(&piles_path).map_err(|e| e.to_string())?;
    }
    
    Ok(piles_path.to_string_lossy().to_string())
}

#[command]
pub async fn watch_files(directory: String) -> Result<(), String> {
    // This will be implemented with notify crate for file watching
    // For now, return a placeholder
    Ok(())
}