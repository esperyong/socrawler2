//! M3U8 playlist parser

use crate::error::{Result, SocrawlerError};
use crate::models::{EncryptionKey, EncryptionMethod, M3U8Playlist, Segment, Variant};
use url::Url;

/// M3U8 parser
pub struct Parser;

impl Parser {
    /// Parse M3U8 content from a URL
    pub fn parse(content: &str, base_url: &str) -> Result<M3U8Playlist> {
        let lines: Vec<&str> = content.lines().collect();

        if lines.is_empty() || !lines[0].starts_with("#EXTM3U") {
            return Err(SocrawlerError::parse_error("Missing EXTM3U header"));
        }

        // Check if this is a master playlist
        let is_master = content.contains("#EXT-X-STREAM-INF");

        if is_master {
            Self::parse_master(&lines, base_url)
        } else {
            Self::parse_media(&lines, base_url)
        }
    }

    /// Parse a master playlist
    fn parse_master(lines: &[&str], base_url: &str) -> Result<M3U8Playlist> {
        let mut playlist = M3U8Playlist::new_master();
        let mut i = 0;

        while i < lines.len() {
            let line = lines[i].trim();

            if line.starts_with("#EXT-X-VERSION:") {
                playlist.version = Self::parse_version(line)?;
            } else if line.starts_with("#EXT-X-STREAM-INF:") {
                let variant = Self::parse_stream_inf(line, lines.get(i + 1).copied(), base_url)?;
                playlist.variants.push(variant);
                i += 1; // Skip the URI line
            }

            i += 1;
        }

        Ok(playlist)
    }

    /// Parse a media playlist
    fn parse_media(lines: &[&str], base_url: &str) -> Result<M3U8Playlist> {
        let mut playlist = M3U8Playlist::new();
        let mut current_duration: Option<f64> = None;
        let mut segment_index = 0u32;

        for line in lines {
            let line = line.trim();

            if line.starts_with("#EXT-X-VERSION:") {
                playlist.version = Self::parse_version(line)?;
            } else if line.starts_with("#EXT-X-TARGETDURATION:") {
                playlist.target_duration = Self::parse_target_duration(line)?;
            } else if line.starts_with("#EXT-X-MEDIA-SEQUENCE:") {
                playlist.media_sequence = Self::parse_media_sequence(line)?;
            } else if line.starts_with("#EXT-X-KEY:") {
                playlist.encryption = Some(Self::parse_key(line, base_url)?);
            } else if line.starts_with("#EXTINF:") {
                current_duration = Some(Self::parse_extinf(line)?);
            } else if line.starts_with("#EXT-X-ENDLIST") {
                playlist.end_list = true;
            } else if !line.starts_with('#') && !line.is_empty() {
                // This is a segment URI
                if let Some(duration) = current_duration.take() {
                    let uri = Self::resolve_url(line, base_url)?;
                    playlist
                        .segments
                        .push(Segment::new(segment_index, uri, duration));
                    segment_index += 1;
                }
            }
        }

        Ok(playlist)
    }

    /// Parse version from #EXT-X-VERSION:N
    fn parse_version(line: &str) -> Result<u8> {
        let value = line
            .strip_prefix("#EXT-X-VERSION:")
            .ok_or_else(|| SocrawlerError::parse_error("Invalid VERSION tag"))?;
        value
            .trim()
            .parse()
            .map_err(|_| SocrawlerError::parse_error("Invalid version number"))
    }

    /// Parse target duration from #EXT-X-TARGETDURATION:N
    fn parse_target_duration(line: &str) -> Result<f64> {
        let value = line
            .strip_prefix("#EXT-X-TARGETDURATION:")
            .ok_or_else(|| SocrawlerError::parse_error("Invalid TARGETDURATION tag"))?;
        value
            .trim()
            .parse()
            .map_err(|_| SocrawlerError::parse_error("Invalid target duration"))
    }

    /// Parse media sequence from #EXT-X-MEDIA-SEQUENCE:N
    fn parse_media_sequence(line: &str) -> Result<u64> {
        let value = line
            .strip_prefix("#EXT-X-MEDIA-SEQUENCE:")
            .ok_or_else(|| SocrawlerError::parse_error("Invalid MEDIA-SEQUENCE tag"))?;
        value
            .trim()
            .parse()
            .map_err(|_| SocrawlerError::parse_error("Invalid media sequence"))
    }

    /// Parse segment duration from #EXTINF:duration,
    fn parse_extinf(line: &str) -> Result<f64> {
        let value = line
            .strip_prefix("#EXTINF:")
            .ok_or_else(|| SocrawlerError::parse_error("Invalid EXTINF tag"))?;
        let duration_str = value.split(',').next().unwrap_or("").trim();
        duration_str
            .parse()
            .map_err(|_| SocrawlerError::parse_error("Invalid segment duration"))
    }

    /// Parse encryption key from #EXT-X-KEY:attributes
    fn parse_key(line: &str, base_url: &str) -> Result<EncryptionKey> {
        let attrs = line
            .strip_prefix("#EXT-X-KEY:")
            .ok_or_else(|| SocrawlerError::parse_error("Invalid KEY tag"))?;

        let mut method = EncryptionMethod::None;
        let mut uri = String::new();
        let mut iv: Option<[u8; 16]> = None;

        for attr in Self::parse_attributes(attrs) {
            match attr.0 {
                "METHOD" => {
                    method = match attr.1 {
                        "NONE" => EncryptionMethod::None,
                        "AES-128" => EncryptionMethod::Aes128,
                        "SAMPLE-AES" => EncryptionMethod::SampleAes,
                        _ => {
                            return Err(SocrawlerError::parse_error(format!(
                                "Unknown encryption method: {}",
                                attr.1
                            )));
                        }
                    };
                }
                "URI" => {
                    uri = Self::resolve_url(attr.1.trim_matches('"'), base_url)?;
                }
                "IV" => {
                    iv = Some(Self::parse_iv(attr.1)?);
                }
                _ => {}
            }
        }

        Ok(EncryptionKey {
            method,
            uri,
            iv,
            key_data: None,
        })
    }

    /// Parse IV from hex string (0x... or plain hex)
    fn parse_iv(value: &str) -> Result<[u8; 16]> {
        let hex_str = value.strip_prefix("0x").unwrap_or(value);
        let bytes = hex::decode(hex_str)
            .map_err(|_| SocrawlerError::parse_error("Invalid IV hex string"))?;

        if bytes.len() != 16 {
            return Err(SocrawlerError::parse_error("IV must be 16 bytes"));
        }

        let mut iv = [0u8; 16];
        iv.copy_from_slice(&bytes);
        Ok(iv)
    }

    /// Parse stream info from #EXT-X-STREAM-INF:attributes
    fn parse_stream_inf(line: &str, uri_line: Option<&str>, base_url: &str) -> Result<Variant> {
        let attrs = line
            .strip_prefix("#EXT-X-STREAM-INF:")
            .ok_or_else(|| SocrawlerError::parse_error("Invalid STREAM-INF tag"))?;

        let uri_line =
            uri_line.ok_or_else(|| SocrawlerError::parse_error("Missing variant URI"))?;
        let uri = Self::resolve_url(uri_line.trim(), base_url)?;

        let mut variant = Variant::new(uri, 0);

        for attr in Self::parse_attributes(attrs) {
            match attr.0 {
                "BANDWIDTH" => {
                    variant.bandwidth = attr
                        .1
                        .parse()
                        .map_err(|_| SocrawlerError::parse_error("Invalid bandwidth"))?;
                }
                "RESOLUTION" => {
                    if let Some((w, h)) = attr.1.split_once('x') {
                        let width: u32 = w
                            .parse()
                            .map_err(|_| SocrawlerError::parse_error("Invalid resolution width"))?;
                        let height: u32 = h.parse().map_err(|_| {
                            SocrawlerError::parse_error("Invalid resolution height")
                        })?;
                        variant.resolution = Some((width, height));
                    }
                }
                "CODECS" => {
                    variant.codecs = Some(attr.1.trim_matches('"').to_string());
                }
                "NAME" => {
                    variant.name = Some(attr.1.trim_matches('"').to_string());
                }
                _ => {}
            }
        }

        Ok(variant)
    }

    /// Parse attribute list (KEY=VALUE,KEY=VALUE,...)
    fn parse_attributes(attrs: &str) -> Vec<(&str, &str)> {
        let mut result = Vec::new();
        let mut key_start = 0;
        let mut in_quotes = false;

        for (i, c) in attrs.char_indices() {
            match c {
                '"' => in_quotes = !in_quotes,
                ',' if !in_quotes => {
                    if let Some((key, value)) = attrs[key_start..i].split_once('=') {
                        result.push((key.trim(), value.trim()));
                    }
                    key_start = i + 1;
                }
                _ => {}
            }
        }

        // Handle last attribute
        if key_start < attrs.len() {
            if let Some((key, value)) = attrs[key_start..].split_once('=') {
                result.push((key.trim(), value.trim()));
            }
        }

        result
    }

    /// Resolve a potentially relative URL against a base URL
    pub fn resolve_url(uri: &str, base_url: &str) -> Result<String> {
        if uri.starts_with("http://") || uri.starts_with("https://") {
            return Ok(uri.to_string());
        }

        let base = Url::parse(base_url)?;
        let resolved = base.join(uri)?;
        Ok(resolved.to_string())
    }
}
