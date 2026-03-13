//! M3U8 playlist data model

use super::{EncryptionKey, Segment};
use serde::{Deserialize, Serialize};

/// Parsed M3U8 playlist
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct M3U8Playlist {
    /// HLS protocol version
    pub version: u8,
    /// Maximum segment duration in seconds
    pub target_duration: f64,
    /// Starting segment sequence number
    pub media_sequence: u64,
    /// List of segments
    pub segments: Vec<Segment>,
    /// Encryption information (if encrypted)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub encryption: Option<EncryptionKey>,
    /// Whether this is a master playlist
    pub is_master: bool,
    /// Variant streams (for master playlist)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub variants: Vec<Variant>,
    /// Whether playlist has ENDLIST tag
    pub end_list: bool,
}

/// Variant stream in master playlist
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Variant {
    /// Bandwidth in bits per second
    pub bandwidth: u64,
    /// Resolution (width, height)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolution: Option<(u32, u32)>,
    /// Codec string
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codecs: Option<String>,
    /// URL to variant playlist
    pub uri: String,
    /// Display name
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl M3U8Playlist {
    /// Create a new media playlist
    pub fn new() -> Self {
        Self {
            version: 3,
            target_duration: 0.0,
            media_sequence: 0,
            segments: Vec::new(),
            encryption: None,
            is_master: false,
            variants: Vec::new(),
            end_list: false,
        }
    }

    /// Create a new master playlist
    pub fn new_master() -> Self {
        Self {
            is_master: true,
            ..Self::new()
        }
    }

    /// Get total duration of all segments
    pub fn total_duration(&self) -> f64 {
        self.segments.iter().map(|s| s.duration).sum()
    }

    /// Get the number of segments
    pub fn segment_count(&self) -> usize {
        self.segments.len()
    }

    /// Get completed segment count
    pub fn completed_count(&self) -> usize {
        self.segments.iter().filter(|s| s.is_completed()).count()
    }

    /// Get failed segment count
    pub fn failed_count(&self) -> usize {
        self.segments.iter().filter(|s| s.is_failed()).count()
    }

    /// Check if all segments are completed
    pub fn is_complete(&self) -> bool {
        self.segments.iter().all(|s| s.is_completed())
    }

    /// Check if playlist is encrypted
    pub fn is_encrypted(&self) -> bool {
        self.encryption.is_some()
    }
}

impl Default for M3U8Playlist {
    fn default() -> Self {
        Self::new()
    }
}

impl Variant {
    /// Create a new variant
    pub fn new(uri: String, bandwidth: u64) -> Self {
        Self {
            bandwidth,
            resolution: None,
            codecs: None,
            uri,
            name: None,
        }
    }

    /// Get a human-readable quality label
    pub fn quality_label(&self) -> String {
        if let Some((width, height)) = self.resolution {
            format!("{}p", height.min(width.max(height)))
        } else {
            format!("{} kbps", self.bandwidth / 1000)
        }
    }
}
