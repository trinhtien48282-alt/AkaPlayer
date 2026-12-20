use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Stopped,
    Playing,
    Paused,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct QueueItem {
    pub id: u64,
    pub path: String,
    pub title: String,
    /// Known once the file has been opened for playback.
    pub duration_ms: Option<u64>,
    /// Set when the file could not be played.
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlayerError {
    pub code: String,
    pub message: String,
}

/// Everything the UI needs except the position (which changes constantly).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlayerState {
    pub status: Status,
    pub queue: Vec<QueueItem>,
    pub current_index: Option<usize>,
    /// Slider value, 0.0 to 1.0.
    pub volume: f32,
    /// 0.5 to 2.0, pitch preserved.
    pub speed: f32,
    pub error: Option<PlayerError>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Snapshot {
    pub state: PlayerState,
    pub position_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Rejected {
    pub path: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct AddReport {
    pub added: usize,
    pub rejected: Vec<Rejected>,
}

/// Events pushed from the audio thread. The Tauri layer turns these into
/// `player://state` and `player://position` events.
#[derive(Debug, Clone)]
pub enum AudioEvent {
    State(PlayerState),
    Position(u64),
}
