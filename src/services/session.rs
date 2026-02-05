//! Session management for resume support

use crate::config::Config;
use crate::error::{Result, SocrawlerError};
use crate::models::DownloadSession;
use std::path::{Path, PathBuf};
use tokio::fs;

/// Session manager for save/load operations
pub struct SessionManager {
    config: Config,
}

impl SessionManager {
    /// Create a new session manager
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    /// Get the session file path for a session ID
    fn session_path(&self, session_id: &str) -> PathBuf {
        self.config
            .sessions_dir()
            .join(format!("{}.json", session_id))
    }

    /// Save a session to disk (atomic write-then-rename)
    pub async fn save(&self, session: &DownloadSession) -> Result<()> {
        let sessions_dir = self.config.sessions_dir();
        fs::create_dir_all(&sessions_dir).await?;

        let path = self.session_path(&session.id);
        let temp_path = path.with_extension("json.tmp");

        let json = serde_json::to_string_pretty(session).map_err(|e| {
            SocrawlerError::session_error(format!("Failed to serialize session: {}", e))
        })?;

        fs::write(&temp_path, json).await?;
        fs::rename(&temp_path, &path).await?;

        Ok(())
    }

    /// Load a session from disk
    pub async fn load(&self, session_id: &str) -> Result<Option<DownloadSession>> {
        let path = self.session_path(session_id);

        if !path.exists() {
            return Ok(None);
        }

        let json = fs::read_to_string(&path).await?;
        let session: DownloadSession = serde_json::from_str(&json).map_err(|e| {
            SocrawlerError::session_error(format!("Failed to parse session: {}", e))
        })?;

        Ok(Some(session))
    }

    /// Load a session by URL and output path
    pub async fn load_by_params(
        &self,
        url: &str,
        output_path: &Path,
    ) -> Result<Option<DownloadSession>> {
        let session_id = DownloadSession::calculate_id(url, output_path);
        self.load(&session_id).await
    }

    /// Delete a session file
    pub async fn delete(&self, session_id: &str) -> Result<()> {
        let path = self.session_path(session_id);
        if path.exists() {
            fs::remove_file(&path).await?;
        }
        Ok(())
    }

    /// Validate a loaded session
    /// Check that temporary files still exist for completed segments
    pub async fn validate(&self, session: &mut DownloadSession) -> Result<bool> {
        let mut valid = true;

        for segment in session.playlist.segments.iter_mut() {
            if segment.is_completed() {
                if let Some(ref path) = segment.local_path {
                    if !path.exists() {
                        // File is missing, mark segment as pending
                        segment.status = crate::models::SegmentStatus::Pending;
                        segment.local_path = None;
                        segment.byte_size = None;
                        valid = false;
                    }
                }
            }
        }

        Ok(valid)
    }
}
