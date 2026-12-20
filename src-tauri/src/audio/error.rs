use thiserror::Error;

/// Errors produced by the audio module. Knows nothing about Tauri.
/// `code()` is stable and machine-readable; `Display` is human-readable.
#[derive(Debug, Error)]
pub enum AudioError {
    #[error("File not found: {0}")]
    FileMissing(String),
    #[error("Unsupported format: {0}")]
    UnsupportedFormat(String),
    #[error("Could not decode {0}")]
    DecodeFailed(String),
    #[error("Could not read file: {0}")]
    Io(String),
    #[error("Audio output unavailable: {0}")]
    Device(String),
    #[error("Seek failed: {0}")]
    SeekFailed(String),
    #[error("{0}")]
    InvalidArgument(String),
    #[error("The audio engine is not responding")]
    EngineUnavailable,
}

impl AudioError {
    pub fn code(&self) -> &'static str {
        match self {
            AudioError::FileMissing(_) => "file_missing",
            AudioError::UnsupportedFormat(_) => "unsupported_format",
            AudioError::DecodeFailed(_) => "decode_failed",
            AudioError::Io(_) => "io_error",
            AudioError::Device(_) => "audio_device",
            AudioError::SeekFailed(_) => "seek_failed",
            AudioError::InvalidArgument(_) => "invalid_argument",
            AudioError::EngineUnavailable => "engine_unavailable",
        }
    }

    /// True when only this one file is the problem (the engine may skip it).
    pub fn is_track_error(&self) -> bool {
        matches!(
            self,
            AudioError::FileMissing(_)
                | AudioError::UnsupportedFormat(_)
                | AudioError::DecodeFailed(_)
                | AudioError::Io(_)
        )
    }
}
