//! Audio playback. Knows nothing about Tauri.
//!
//! Only `engine` talks to the playback library; the rest of the app uses the
//! `Engine` handle and the types below.

pub mod engine;
pub mod error;
pub mod track;
pub mod types;

pub use engine::{Emitter, Engine};
pub use error::AudioError;
pub use types::{AddReport, AudioEvent, PlayerError, PlayerState, QueueItem, Snapshot, Status};
