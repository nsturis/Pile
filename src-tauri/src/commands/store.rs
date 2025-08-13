use serde_json::Value;
use tauri::{command, AppHandle, Manager};
use tauri_plugin_store::StoreExt;

#[command]
pub async fn store_get(
    app: AppHandle,
    key: String,
) -> Result<Option<Value>, String> {
    let store = app.store("settings.json").map_err(|e| e.to_string())?;
    
    Ok(store.get(&key).cloned())
}

#[command]
pub async fn store_set(
    app: AppHandle,
    key: String,
    value: Value,
) -> Result<(), String> {
    let store = app.store("settings.json").map_err(|e| e.to_string())?;
    
    store.set(&key, value);
    store.save().map_err(|e| e.to_string())?;
    
    Ok(())
}

#[command]
pub async fn store_delete(
    app: AppHandle,
    key: String,
) -> Result<(), String> {
    let store = app.store("settings.json").map_err(|e| e.to_string())?;
    
    store.delete(&key);
    store.save().map_err(|e| e.to_string())?;
    
    Ok(())
}

#[command]
pub async fn store_clear(app: AppHandle) -> Result<(), String> {
    let store = app.store("settings.json").map_err(|e| e.to_string())?;
    
    store.clear();
    store.save().map_err(|e| e.to_string())?;
    
    Ok(())
}