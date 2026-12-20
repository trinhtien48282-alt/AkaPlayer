pub mod audio;
pub mod commands;
pub mod error;
pub mod state;

use std::sync::Arc;

use tauri::{Emitter, Manager};

use audio::{AudioEvent, Engine};
use state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            // The audio thread knows nothing about Tauri. It reports through
            // this closure, which turns its events into frontend events.
            let handle = app.handle().clone();
            let engine = Engine::new(Arc::new(move |event| match event {
                AudioEvent::State(state) => {
                    let _ = handle.emit("player://state", state);
                }
                AudioEvent::Position(ms) => {
                    let _ = handle.emit("player://position", ms);
                }
            }))?;
            app.manage(AppState { engine });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app::app_info,
            commands::player::player_snapshot,
            commands::player::player_pick_files,
            commands::player::player_play,
            commands::player::player_pause,
            commands::player::player_toggle,
            commands::player::player_next,
            commands::player::player_prev,
            commands::player::player_seek,
            commands::player::player_set_volume,
            commands::player::player_set_speed,
            commands::player::player_clear_queue,
        ])
        .run(tauri::generate_context!())
        .expect("error while running AkaPlayer");
}
