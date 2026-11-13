mod args;
mod deps;
mod download;
mod progress;
mod settings;
mod url;

use tauri::AppHandle;

#[tauri::command]
fn get_settings(app: AppHandle) -> settings::Settings {
  settings::load(&app)
}

#[tauri::command]
fn save_settings(app: AppHandle, s: settings::Settings) -> Result<(), String> {
  settings::validate(&s)?;
  settings::save(&app, &s)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  tauri::Builder::default()
    .plugin(tauri_plugin_dialog::init())
    .plugin(tauri_plugin_clipboard_manager::init())
    .manage(download::Manager::new())
    .invoke_handler(tauri::generate_handler![
      deps::ensure_deps,
      deps::update_deps,
      download::classify_url,
      download::start_download,
      download::cancel_download,
      get_settings,
      save_settings
    ])
    .setup(|app| {
      if cfg!(debug_assertions) {
        app.handle().plugin(
          tauri_plugin_log::Builder::default()
            .level(log::LevelFilter::Info)
            .build(),
        )?;
      }
      Ok(())
    })
    .run(tauri::generate_context!())
    .expect("error while building tauri application");
}
