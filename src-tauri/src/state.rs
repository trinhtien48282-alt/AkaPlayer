use crate::audio::Engine;

/// Shared application state, managed by Tauri.
pub struct AppState {
    pub engine: Engine,
}
