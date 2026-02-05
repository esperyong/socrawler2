//! Data models for socrawler

pub mod encryption;
pub mod playlist;
pub mod segment;
pub mod session;

pub use encryption::{EncryptionKey, EncryptionMethod};
pub use playlist::{M3U8Playlist, Variant};
pub use segment::{Segment, SegmentStatus};
pub use session::{DownloadSession, SessionState};
