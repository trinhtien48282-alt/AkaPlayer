use serde::Serialize;
use thiserror::Error;

/// Application error sent to the frontend as `{ "code": "...", "message": "..." }`.
/// `code` is stable and machine-readable; `message` is human-readable.
/// Later phases add variants such as `file_missing`, `decode_failed`, `auth_expired`.
#[derive(Debug, Error, Serialize)]
#[serde(tag = "code", content = "message", rename_all = "snake_case")]
pub enum AppError {
    #[error("{0}")]
    Internal(String),
}
