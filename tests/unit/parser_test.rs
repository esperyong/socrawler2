//! Unit tests for M3U8 parser

use socrawler::services::Parser;

#[test]
fn test_parse_simple_playlist() {
    let content = r#"#EXTM3U
#EXT-X-VERSION:3
#EXT-X-TARGETDURATION:10
#EXT-X-MEDIA-SEQUENCE:0
#EXTINF:9.5,
segment0.ts
#EXTINF:10.0,
segment1.ts
#EXTINF:10.0,
segment2.ts
#EXT-X-ENDLIST
"#;

    let playlist = Parser::parse(content, "https://example.com/video/playlist.m3u8").unwrap();

    assert!(!playlist.is_master);
    assert_eq!(playlist.version, 3);
    assert_eq!(playlist.target_duration, 10.0);
    assert_eq!(playlist.media_sequence, 0);
    assert_eq!(playlist.segments.len(), 3);
    assert!(playlist.end_list);

    // Check first segment
    let seg0 = &playlist.segments[0];
    assert_eq!(seg0.index, 0);
    assert_eq!(seg0.duration, 9.5);
    assert_eq!(seg0.uri, "https://example.com/video/segment0.ts");

    // Check second segment
    let seg1 = &playlist.segments[1];
    assert_eq!(seg1.index, 1);
    assert_eq!(seg1.duration, 10.0);
    assert_eq!(seg1.uri, "https://example.com/video/segment1.ts");
}

#[test]
fn test_parse_master_playlist() {
    let content = r#"#EXTM3U
#EXT-X-VERSION:3
#EXT-X-STREAM-INF:BANDWIDTH=5000000,RESOLUTION=1920x1080,CODECS="avc1.640028,mp4a.40.2"
1080p/playlist.m3u8
#EXT-X-STREAM-INF:BANDWIDTH=2500000,RESOLUTION=1280x720,CODECS="avc1.4d401f,mp4a.40.2"
720p/playlist.m3u8
#EXT-X-STREAM-INF:BANDWIDTH=1000000,RESOLUTION=854x480
480p/playlist.m3u8
"#;

    let playlist = Parser::parse(content, "https://example.com/master.m3u8").unwrap();

    assert!(playlist.is_master);
    assert_eq!(playlist.variants.len(), 3);

    // Check first variant (1080p)
    let v1 = &playlist.variants[0];
    assert_eq!(v1.bandwidth, 5000000);
    assert_eq!(v1.resolution, Some((1920, 1080)));
    assert_eq!(v1.codecs, Some("avc1.640028,mp4a.40.2".to_string()));
    assert_eq!(v1.uri, "https://example.com/1080p/playlist.m3u8");

    // Check second variant (720p)
    let v2 = &playlist.variants[1];
    assert_eq!(v2.bandwidth, 2500000);
    assert_eq!(v2.resolution, Some((1280, 720)));
    assert_eq!(v2.uri, "https://example.com/720p/playlist.m3u8");

    // Check third variant (480p)
    let v3 = &playlist.variants[2];
    assert_eq!(v3.bandwidth, 1000000);
    assert_eq!(v3.resolution, Some((854, 480)));
    assert_eq!(v3.uri, "https://example.com/480p/playlist.m3u8");
}

#[test]
fn test_url_resolution_relative() {
    let base_url = "https://example.com/videos/playlist.m3u8";

    // Same directory
    let resolved = Parser::resolve_url("segment.ts", base_url).unwrap();
    assert_eq!(resolved, "https://example.com/videos/segment.ts");

    // Subdirectory
    let resolved = Parser::resolve_url("hd/segment.ts", base_url).unwrap();
    assert_eq!(resolved, "https://example.com/videos/hd/segment.ts");

    // Parent directory
    let resolved = Parser::resolve_url("../other/segment.ts", base_url).unwrap();
    assert_eq!(resolved, "https://example.com/other/segment.ts");
}

#[test]
fn test_url_resolution_absolute() {
    let base_url = "https://example.com/videos/playlist.m3u8";

    // Absolute URL should be unchanged
    let resolved = Parser::resolve_url("https://cdn.example.com/segment.ts", base_url).unwrap();
    assert_eq!(resolved, "https://cdn.example.com/segment.ts");

    // HTTP absolute URL
    let resolved = Parser::resolve_url("http://cdn.example.com/segment.ts", base_url).unwrap();
    assert_eq!(resolved, "http://cdn.example.com/segment.ts");
}

#[test]
fn test_parse_missing_extm3u() {
    let content = "#EXT-X-VERSION:3\n#EXTINF:10.0,\nsegment.ts";
    let result = Parser::parse(content, "https://example.com/playlist.m3u8");
    assert!(result.is_err());
}

#[test]
fn test_parse_encrypted_playlist() {
    let content = r#"#EXTM3U
#EXT-X-VERSION:3
#EXT-X-TARGETDURATION:10
#EXT-X-MEDIA-SEQUENCE:0
#EXT-X-KEY:METHOD=AES-128,URI="https://example.com/key.bin",IV=0x00000000000000000000000000000001
#EXTINF:9.5,
segment0.ts
#EXTINF:10.0,
segment1.ts
#EXT-X-ENDLIST
"#;

    let playlist = Parser::parse(content, "https://example.com/playlist.m3u8").unwrap();

    assert!(playlist.is_encrypted());
    let encryption = playlist.encryption.as_ref().unwrap();
    assert_eq!(
        encryption.method,
        socrawler::models::EncryptionMethod::Aes128
    );
    assert_eq!(encryption.uri, "https://example.com/key.bin");

    let expected_iv: [u8; 16] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1];
    assert_eq!(encryption.iv, Some(expected_iv));
}

#[test]
fn test_total_duration() {
    let content = r#"#EXTM3U
#EXT-X-VERSION:3
#EXT-X-TARGETDURATION:10
#EXTINF:9.5,
segment0.ts
#EXTINF:10.0,
segment1.ts
#EXTINF:8.5,
segment2.ts
#EXT-X-ENDLIST
"#;

    let playlist = Parser::parse(content, "https://example.com/playlist.m3u8").unwrap();
    assert!((playlist.total_duration() - 28.0).abs() < 0.001);
}
