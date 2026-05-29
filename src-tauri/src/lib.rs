use crate::commands::AppState;
use crate::db::Db;
use crate::tray::setup_tray;
use tauri::Manager;

mod commands;
mod db;
mod models;
mod tray;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }

            let app_data_dir = app
                .path()
                .app_data_dir()
                .expect("Failed to resolve app data dir");
            std::fs::create_dir_all(&app_data_dir).ok();

            let db = Db::new(app_data_dir);
            db.init_tables().expect("Failed to initialize database");

            app.manage(AppState { db });

            setup_tray(app)?;

            Ok(())
        })
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            commands::get_all_notes,
            commands::create_note,
            commands::update_note,
            commands::delete_note,
            commands::get_note,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
