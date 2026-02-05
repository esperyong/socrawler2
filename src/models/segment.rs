//! Segment data model

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Single video segment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Segment {
    /// Segment index (0-based)
    pub index: u32,
    /// Segment URL (relative or absolute)
    pub uri: String,
    /// Segment duration in seconds
    pub duration: f64,
    /// Download status
    pub status: SegmentStatus,
    /// Local temporary file path (after download)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub local_path: Option<PathBuf>,
    /// Downloaded file size in bytes
    #[serde(skip_serializing_if = "Option::is_none")]
    pub byte_size: Option<u64>,
    /// Error message if failed
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Number of retries attempted
    #[serde(default)]
    pub retries: u32,
}

/// Segment download status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SegmentStatus {
    /// Waiting to be downloaded
    #[default]
    Pending,
    /// Currently downloading
    Downloading,
    /// Successfully downloaded
    Completed,
    /// Failed after max retries
    Failed,
}

impl Segment {
    /// Create a new pending segment
    pub fn new(index: u32, uri: String, duration: f64) -> Self {
        Self {
            index,
            uri,
            duration,
            status: SegmentStatus::Pending,
            local_path: None,
            byte_size: None,
            error: None,
            retries: 0,
        }
    }

    /// Check if segment needs to be downloaded
    pub fn is_pending(&self) -> bool {
        matches!(self.status, SegmentStatus::Pending)
    }

    /// Check if segment was successfully downloaded
    pub fn is_completed(&self) -> bool {
        matches!(self.status, SegmentStatus::Completed)
    }

    /// Check if segment failed to download
    pub fn is_failed(&self) -> bool {
        matches!(self.status, SegmentStatus::Failed)
    }

    /// Mark segment as downloading
    pub fn set_downloading(&mut self) {
        self.status = SegmentStatus::Downloading;
    }

    /// Mark segment as completed
    pub fn set_completed(&mut self, local_path: PathBuf, byte_size: u64) {
        self.status = SegmentStatus::Completed;
        self.local_path = Some(local_path);
        self.byte_size = Some(byte_size);
        self.error = None;
    }

    /// Mark segment as failed
    pub fn set_failed(&mut self, error: String) {
        self.status = SegmentStatus::Failed;
        self.error = Some(error);
    }

    /// Increment retry counter and reset to pending
    pub fn retry(&mut self) {
        self.retries += 1;
        self.status = SegmentStatus::Pending;
        self.error = None;
    }
}
