use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};
use thiserror::Error;

use crate::audio::AudioError;

/// Application error sent to the frontend as `{ "code": "...", "message": "..." }`.
/// `code` is stable and machine-readable; `message` is human-readable.
#[derive(Debug, Error)]
pub enum AppError {
    #[error("{0}")]
    Internal(String),
    #[error(transparent)]
    Audio(#[from] AudioError),
}

impl AppError {
    pub fn code(&self) -> &'static str {
        match self {
            AppError::Internal(_) => "internal",
            AppError::Audio(e) => e.code(),
        }
    }
}

impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut s = serializer.serialize_struct("AppError", 2)?;
        s.serialize_field("code", self.code())?;
        s.serialize_field("message", &self.to_string())?;
        s.end()
    }
}
