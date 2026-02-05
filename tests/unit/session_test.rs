//! Unit tests for session management

use socrawler::models::{DownloadSession, M3U8Playlist, Segment, SessionState};
use std::path::PathBuf;

#[test]
fn test_session_id_calculation() {
    let url1 = "https://example.com/video.m3u8";
    let path1 = PathBuf::from("/Users/test/video.ts");

    let url2 = "https://example.com/video.m3u8";
    let path2 = PathBuf::from("/Users/test/video.ts");

    let url3 = "https://example.com/other.m3u8";
    let path3 = PathBuf::from("/Users/test/video.ts");

    // Same URL and path should produce same ID
    let id1 = DownloadSession::calculate_id(url1, &path1);
    let id2 = DownloadSession::calculate_id(url2, &path2);
    assert_eq!(id1, id2);

    // Different URL should produce different ID
    let id3 = DownloadSession::calculate_id(url3, &path3);
    assert_ne!(id1, id3);

    // ID should be 64 hex chars (SHA256)
    assert_eq!(id1.len(), 64);
    assert!(id1.chars().all(|c| c.is_ascii_hexdigit()));
}

#[test]
fn test_session_state_transitions() {
    let playlist = M3U8Playlist::new();
    let mut session = DownloadSession::new(
        "https://example.com/video.m3u8".to_string(),
        PathBuf::from("/tmp/video.ts"),
        playlist,
    );

    // Initial state should be Downloading
    assert_eq!(session.state, SessionState::Downloading);
    assert!(session.is_resumable());

    // Pause
    session.pause();
    assert_eq!(session.state, SessionState::Paused);
    assert!(session.is_resumable());

    // Resume
    session.resume();
    assert_eq!(session.state, SessionState::Downloading);
    assert!(session.is_resumable());

    // Complete
    session.complete();
    assert_eq!(session.state, SessionState::Completed);
    assert!(!session.is_resumable());
}

#[test]
fn test_session_progress_calculation() {
    let mut playlist = M3U8Playlist::new();
    playlist
        .segments
        .push(Segment::new(0, "seg0.ts".to_string(), 10.0));
    playlist
        .segments
        .push(Segment::new(1, "seg1.ts".to_string(), 10.0));
    playlist
        .segments
        .push(Segment::new(2, "seg2.ts".to_string(), 10.0));
    playlist
        .segments
        .push(Segment::new(3, "seg3.ts".to_string(), 10.0));

    let session = DownloadSession::new(
        "https://example.com/video.m3u8".to_string(),
        PathBuf::from("/tmp/video.ts"),
        playlist,
    );

    // 0% complete initially
    assert!((session.progress_percent() - 0.0).abs() < 0.001);
}

#[test]
fn test_segment_status_updates() {
    let mut segment = Segment::new(0, "https://example.com/seg0.ts".to_string(), 10.0);

    // Initial state
    assert!(segment.is_pending());
    assert!(!segment.is_completed());
    assert!(!segment.is_failed());
    assert_eq!(segment.retries, 0);

    // Mark as downloading
    segment.set_downloading();
    assert!(!segment.is_pending());

    // Mark as completed
    segment.set_completed(PathBuf::from("/tmp/0.ts"), 12345);
    assert!(segment.is_completed());
    assert_eq!(segment.local_path, Some(PathBuf::from("/tmp/0.ts")));
    assert_eq!(segment.byte_size, Some(12345));

    // Create another segment and test failure
    let mut segment2 = Segment::new(1, "https://example.com/seg1.ts".to_string(), 10.0);
    segment2.set_failed("Network error".to_string());
    assert!(segment2.is_failed());
    assert_eq!(segment2.error, Some("Network error".to_string()));

    // Test retry
    segment2.retry();
    assert!(segment2.is_pending());
    assert_eq!(segment2.retries, 1);
    assert!(segment2.error.is_none());
}

#[test]
fn test_session_timestamps() {
    let playlist = M3U8Playlist::new();
    let mut session = DownloadSession::new(
        "https://example.com/video.m3u8".to_string(),
        PathBuf::from("/tmp/video.ts"),
        playlist,
    );

    let created_at = session.created_at;
    let updated_at = session.updated_at;

    // created_at and updated_at should be equal initially
    assert_eq!(created_at, updated_at);

    // After touch, updated_at should change
    std::thread::sleep(std::time::Duration::from_millis(10));
    session.touch();

    assert_eq!(session.created_at, created_at);
    assert!(session.updated_at > updated_at);
}
