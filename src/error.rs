use thiserror::Error;
use crate::ffi::DWORD;

/// App-wide error type.
#[derive(Debug, Error)]
pub enum AppError {
    #[error("Win32 API error: {0}")]
    Win32(DWORD),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("UTF-8 error: {0}")]
    Utf8(#[from] std::string::FromUtf8Error),
    #[error("{0}")]
    Other(String),
}

impl AppError {
    pub fn other(msg: impl Into<String>) -> Self {
        Self::Other(msg.into())
    }
}

impl From<DWORD> for AppError {
    fn from(e: DWORD) -> Self {
        Self::Win32(e)
    }
}

pub type AppResult<T> = Result<T, AppError>;

