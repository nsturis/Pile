#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod file_operations;
mod index;
mod store;
mod ai;

use tauri::Manager;
use tauri_plugin_store::StoreBuilder;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            #[cfg(desktop)]
            {
                use tauri_plugin_window_state::{AppHandleExt, StateFlags};
                let _ = app.manage(
                    tauri_plugin_window_state::Builder::new()
                        .with_state_flags(StateFlags::all())
                        .build(),
                );
                let _ = app.restore_state();
            }

            // Initialize the store
            let store = StoreBuilder::new("settings.json").build(app.handle().clone());
            match store.load() {
                Ok(_) => {}
                Err(err) => {
                    println!("Failed to load store: {}", err);
                }
            }

            // Set up window specific configurations
            #[cfg(target_os = "macos")]
            {
                let window = app.get_webview_window("main").unwrap();
                use tauri::window::Effect;
                use tauri::window::EffectState;
                
                // Apply macOS specific window effects
                window.set_effects(Some(tauri::window::WindowEffectsConfig {
                    effects: vec![Effect::UnderWindowBackground],
                    state: Some(EffectState::FollowsWindowActiveState),
                    radius: Some(10.0),
                    color: None,
                })).ok();
            }

            Ok(())
        })
        .on_window_event(|window, event| {
            #[cfg(desktop)]
            if let tauri::WindowEvent::CloseRequested { .. } = event {
                let app = window.app_handle();
                if let Err(err) = app.save_window_state(StateFlags::all()) {
                    println!("Failed to save window state: {}", err);
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            // File operations
            commands::file::get_files,
            commands::file::get_file,
            commands::file::save_file,
            commands::file::open_file,
            commands::file::delete_file,
            commands::file::rename_file,
            commands::file::get_home_dir,
            commands::file::ensure_piles_directory,
            commands::file::watch_files,
            
            // Index operations
            commands::index::index_load,
            commands::index::index_search,
            commands::index::index_vector_search,
            commands::index::index_update,
            commands::index::index_rebuild,
            
            // Store operations
            commands::store::store_get,
            commands::store::store_set,
            commands::store::store_delete,
            commands::store::store_clear,
            
            // AI operations
            commands::ai::get_ai_key,
            commands::ai::set_ai_key,
            commands::ai::ai_chat,
            commands::ai::ai_embed,
            
            // Utility operations
            commands::utils::parse_frontmatter,
            commands::utils::stringify_frontmatter,
            commands::utils::get_platform,
            commands::utils::open_folder,
            commands::utils::get_app_version,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}