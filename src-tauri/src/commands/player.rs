use std::path::PathBuf;

use tauri::State;
use tauri_plugin_dialog::DialogExt;

use crate::audio::{AddReport, Snapshot};
use crate::error::AppError;
use crate::state::AppState;

// `async` keeps these off the main thread: plain commands run on it, and some
// engine calls wait for the audio thread.

#[tauri::command(async)]
pub fn player_snapshot(state: State<'_, AppState>) -> Result<Snapshot, AppError> {
    Ok(state.engine.snapshot()?)
}

/// Opens the native file picker, adds the chosen files to the queue and starts
/// playing the first one if nothing is playing. `None` means the user cancelled.
#[tauri::command]
pub async fn player_pick_files(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<Option<AddReport>, AppError> {
    let picked = app
        .dialog()
        .file()
        .add_filter("Audio files", &["mp3", "flac", "wav", "ogg"])
        .blocking_pick_files();
    let Some(files) = picked else {
        return Ok(None);
    };
    let paths: Vec<PathBuf> = files.into_iter().filter_map(|f| f.into_path().ok()).collect();
    Ok(Some(state.engine.add_files(paths, true)?))
}

#[tauri::command(async)]
pub fn player_play(state: State<'_, AppState>, index: Option<usize>) -> Result<(), AppError> {
    Ok(state.engine.play(index)?)
}

#[tauri::command(async)]
pub fn player_pause(state: State<'_, AppState>) -> Result<(), AppError> {
    Ok(state.engine.pause()?)
}

#[tauri::command(async)]
pub fn player_toggle(state: State<'_, AppState>) -> Result<(), AppError> {
    Ok(state.engine.toggle()?)
}

#[tauri::command(async)]
pub fn player_next(state: State<'_, AppState>) -> Result<(), AppError> {
    Ok(state.engine.next()?)
}

#[tauri::command(async)]
pub fn player_prev(state: State<'_, AppState>) -> Result<(), AppError> {
    Ok(state.engine.prev()?)
}

#[tauri::command(async)]
pub fn player_seek(state: State<'_, AppState>, position_ms: u64) -> Result<(), AppError> {
    Ok(state.engine.seek(position_ms)?)
}

#[tauri::command(async)]
pub fn player_set_volume(state: State<'_, AppState>, value: f32) -> Result<(), AppError> {
    Ok(state.engine.set_volume(value)?)
}

#[tauri::command(async)]
pub fn player_set_speed(state: State<'_, AppState>, value: f32) -> Result<(), AppError> {
    Ok(state.engine.set_speed(value)?)
}

#[tauri::command(async)]
pub fn player_clear_queue(state: State<'_, AppState>) -> Result<(), AppError> {
    Ok(state.engine.clear_queue()?)
}
