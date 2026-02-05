//! Segment merger for combining TS files and remuxing to MP4

use crate::error::{Result, SocrawlerError};
use crate::models::M3U8Playlist;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use tokio::fs::{self, File};
use tokio::io::{AsyncWriteExt, BufWriter};
use tokio::process::Command;

/// Segment merger
pub struct Merger;

impl Merger {
    /// Check if ffmpeg is available on the system
    pub async fn check_ffmpeg() -> bool {
        Command::new("ffmpeg")
            .arg("-version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .await
            .map(|s| s.success())
            .unwrap_or(false)
    }

    /// Merge all completed segments into a single output file
    /// If output is .mp4, will use ffmpeg to remux from TS
    pub async fn merge(playlist: &M3U8Playlist, output_path: &PathBuf) -> Result<u64> {
        let is_mp4 = output_path
            .extension()
            .map(|ext| ext.eq_ignore_ascii_case("mp4"))
            .unwrap_or(false);

        if is_mp4 {
            Self::merge_to_mp4(playlist, output_path).await
        } else {
            Self::merge_to_ts(playlist, output_path).await
        }
    }

    /// Merge segments directly to TS format
    async fn merge_to_ts(playlist: &M3U8Playlist, output_path: &PathBuf) -> Result<u64> {
        // Ensure parent directory exists
        if let Some(parent) = output_path.parent() {
            fs::create_dir_all(parent).await?;
        }

        let file = File::create(output_path).await?;
        let mut writer = BufWriter::new(file);
        let mut total_size = 0u64;

        // Write segments in order
        for segment in &playlist.segments {
            if let Some(ref local_path) = segment.local_path {
                let data = fs::read(local_path).await?;
                writer.write_all(&data).await?;
                total_size += data.len() as u64;
            }
        }

        writer.flush().await?;

        Ok(total_size)
    }

    /// Merge segments to MP4 format using ffmpeg
    async fn merge_to_mp4(playlist: &M3U8Playlist, output_path: &PathBuf) -> Result<u64> {
        // Check ffmpeg availability
        if !Self::check_ffmpeg().await {
            return Err(SocrawlerError::ffmpeg_error(
                "ffmpeg not found. Please install ffmpeg to output MP4 format, or use .ts extension for output.",
            ));
        }

        // Ensure parent directory exists
        if let Some(parent) = output_path.parent() {
            fs::create_dir_all(parent).await?;
        }

        // Create temp TS file in the same directory
        let temp_ts = Self::temp_ts_path(output_path);

        // Merge to temp TS first
        let total_size = Self::merge_to_ts(playlist, &temp_ts).await?;

        // Remux to MP4 using ffmpeg
        let result = Self::remux_to_mp4(&temp_ts, output_path).await;

        // Clean up temp file
        let _ = fs::remove_file(&temp_ts).await;

        result?;

        // Return the size of the output MP4 (may differ slightly from TS)
        let mp4_size = fs::metadata(output_path).await?.len();
        Ok(mp4_size.max(total_size)) // Use larger value for progress reporting
    }

    /// Generate temp TS file path based on output path
    fn temp_ts_path(output_path: &Path) -> PathBuf {
        let stem = output_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("video");
        let parent = output_path.parent().unwrap_or(Path::new("."));
        parent.join(format!("{}.temp.ts", stem))
    }

    /// Remux TS to MP4 using ffmpeg
    async fn remux_to_mp4(input_ts: &Path, output_mp4: &Path) -> Result<()> {
        let output = Command::new("ffmpeg")
            .args([
                "-y",                    // Overwrite output
                "-i",                    // Input file
                input_ts.to_str().unwrap_or(""),
                "-c",                    // Copy codec (no re-encoding)
                "copy",
                "-bsf:a",                // Audio bitstream filter: convert ADTS to ASC
                "aac_adtstoasc",
                "-movflags",             // Enable fast start for streaming
                "+faststart",
                output_mp4.to_str().unwrap_or(""),
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(SocrawlerError::ffmpeg_error(format!(
                "ffmpeg remux failed: {}",
                stderr.lines().last().unwrap_or("unknown error")
            )));
        }

        Ok(())
    }

    /// Clean up temporary segment files
    pub async fn cleanup(playlist: &M3U8Playlist) -> Result<()> {
        for segment in &playlist.segments {
            if let Some(ref local_path) = segment.local_path {
                if local_path.exists() {
                    let _ = fs::remove_file(local_path).await;
                }
            }
        }

        Ok(())
    }

    /// Clean up a session's temporary directory
    pub async fn cleanup_session_dir(session_temp_dir: &PathBuf) -> Result<()> {
        if session_temp_dir.exists() {
            fs::remove_dir_all(session_temp_dir).await?;
        }
        Ok(())
    }
}
