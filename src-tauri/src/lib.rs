pub mod error;

use error::AppError;
use serde::Serialize;
use tauri::Manager;

#[derive(Debug, Serialize)]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub platform: String,
}

/// Returns basic application info. First real frontend to backend round trip.
#[tauri::command]
fn app_info(app: tauri::AppHandle) -> Result<AppInfo, AppError> {
    let info = app.package_info();
    Ok(AppInfo {
        name: info.name.clone(),
        version: info.version.to_string(),
        platform: std::env::consts::OS.to_string(),
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![app_info])
        .run(tauri::generate_context!())
        .expect("error while running AkaPlayer");
}
