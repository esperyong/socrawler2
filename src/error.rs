//! Error types for socrawler

use thiserror::Error;

/// Result type alias using SocrawlerError
pub type Result<T> = std::result::Result<T, SocrawlerError>;

/// Main error type for socrawler
#[derive(Error, Debug)]
pub enum SocrawlerError {
    /// Failed to fetch URL
    #[error("Failed to fetch URL: {0}")]
    NetworkError(#[from] reqwest::Error),

    /// Invalid M3U8 format
    #[error("Invalid M3U8 format: {0}")]
    ParseError(String),

    /// Decryption failed
    #[error("Decryption failed: {0}")]
    DecryptionError(String),

    /// IO error
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),

    /// URL parsing error
    #[error("Invalid URL: {0}")]
    UrlError(#[from] url::ParseError),

    /// Segment download failed after retries
    #[error("Segment download failed after {retries} retries: {url}")]
    SegmentError { url: String, retries: u32 },

    /// Session error
    #[error("Session error: {0}")]
    SessionError(String),

    /// Invalid argument
    #[error("Invalid argument: {0}")]
    InvalidArgument(String),

    /// User interrupted
    #[error("Operation interrupted by user")]
    Interrupted,

    /// FFmpeg error
    #[error("FFmpeg error: {0}")]
    FfmpegError(String),
}

impl SocrawlerError {
    pub fn parse_error(msg: impl Into<String>) -> Self {
        Self::ParseError(msg.into())
    }

    pub fn decryption_error(msg: impl Into<String>) -> Self {
        Self::DecryptionError(msg.into())
    }

    pub fn session_error(msg: impl Into<String>) -> Self {
        Self::SessionError(msg.into())
    }

    pub fn invalid_argument(msg: impl Into<String>) -> Self {
        Self::InvalidArgument(msg.into())
    }

    pub fn ffmpeg_error(msg: impl Into<String>) -> Self {
        Self::FfmpegError(msg.into())
    }

    pub fn error_code(&self) -> &'static str {
        match self {
            Self::NetworkError(_) => "NETWORK_ERROR",
            Self::ParseError(_) => "PARSE_ERROR",
            Self::DecryptionError(_) => "DECRYPTION_ERROR",
            Self::IoError(_) => "IO_ERROR",
            Self::UrlError(_) => "URL_ERROR",
            Self::SegmentError { .. } => "SEGMENT_ERROR",
            Self::SessionError(_) => "SESSION_ERROR",
            Self::InvalidArgument(_) => "INVALID_ARGUMENT",
            Self::Interrupted => "INTERRUPTED",
            Self::FfmpegError(_) => "FFMPEG_ERROR",
        }
    }
}
