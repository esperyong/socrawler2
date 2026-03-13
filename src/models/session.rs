//! Download session data model for resume support

use super::M3U8Playlist;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

/// Download session for resume support
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadSession {
    /// Session unique ID (SHA256 hash)
    pub id: String,
    /// M3U8 playlist URL
    pub url: String,
    /// Output file path
    pub output_path: PathBuf,
    /// Parsed playlist with segment statuses
    pub playlist: M3U8Playlist,
    /// Session state
    pub state: SessionState,
    /// Creation timestamp
    pub created_at: DateTime<Utc>,
    /// Last update timestamp
    pub updated_at: DateTime<Utc>,
}

/// Session state
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SessionState {
    /// Currently downloading
    #[default]
    Downloading,
    /// Paused by user (Ctrl+C)
    Paused,
    /// All segments completed
    Completed,
    /// Unrecoverable error
    Failed,
}

impl DownloadSession {
    /// Create a new download session
    pub fn new(url: String, output_path: PathBuf, playlist: M3U8Playlist) -> Self {
        let id = Self::calculate_id(&url, &output_path);
        let now = Utc::now();

        Self {
            id,
            url,
            output_path,
            playlist,
            state: SessionState::Downloading,
            created_at: now,
            updated_at: now,
        }
    }

    /// Calculate session ID from URL and output path
    pub fn calculate_id(url: &str, output_path: &Path) -> String {
        let canonical_path = output_path
            .canonicalize()
            .unwrap_or_else(|_| output_path.to_path_buf());

        let input = format!("{}|{}", url, canonical_path.display());
        let mut hasher = Sha256::new();
        hasher.update(input.as_bytes());
        hex::encode(hasher.finalize())
    }

    /// Update the session timestamp
    pub fn touch(&mut self) {
        self.updated_at = Utc::now();
    }

    /// Set session state to paused
    pub fn pause(&mut self) {
        self.state = SessionState::Paused;
        self.touch();
    }

    /// Set session state to downloading
    pub fn resume(&mut self) {
        self.state = SessionState::Downloading;
        self.touch();
    }

    /// Mark session as completed
    pub fn complete(&mut self) {
        self.state = SessionState::Completed;
        self.touch();
    }

    /// Mark session as failed
    pub fn fail(&mut self) {
        self.state = SessionState::Failed;
        self.touch();
    }

    /// Check if session can be resumed
    pub fn is_resumable(&self) -> bool {
        matches!(self.state, SessionState::Paused | SessionState::Downloading)
    }

    /// Get completion percentage
    pub fn progress_percent(&self) -> f64 {
        let total = self.playlist.segment_count();
        if total == 0 {
            return 0.0;
        }
        let completed = self.playlist.completed_count();
        (completed as f64 / total as f64) * 100.0
    }
}

impl SessionState {
    /// Get human-readable state name
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Downloading => "downloading",
            Self::Paused => "paused",
            Self::Completed => "completed",
            Self::Failed => "failed",
        }
    }
}
