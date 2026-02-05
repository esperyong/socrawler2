//! Progress display using indicatif

use crate::models::M3U8Playlist;
use indicatif::{ProgressBar, ProgressStyle};
use std::time::Duration;

/// Progress display for downloads
pub struct ProgressDisplay {
    progress_bar: Option<ProgressBar>,
    quiet: bool,
    total_segments: u64,
    completed_segments: u64,
    total_bytes: u64,
}

impl ProgressDisplay {
    /// Create a new progress display
    pub fn new(quiet: bool) -> Self {
        Self {
            progress_bar: None,
            quiet,
            total_segments: 0,
            completed_segments: 0,
            total_bytes: 0,
        }
    }

    /// Initialize progress bar for a playlist
    pub fn init(&mut self, playlist: &M3U8Playlist, resumed_count: usize) {
        if self.quiet {
            return;
        }

        self.total_segments = playlist.segment_count() as u64;
        self.completed_segments = resumed_count as u64;

        let pb = ProgressBar::new(self.total_segments);
        pb.set_style(
            ProgressStyle::default_bar()
                .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} ({percent}%) {bytes_per_sec} ETA: {eta}")
                .unwrap()
                .progress_chars("#>-"),
        );

        pb.set_position(self.completed_segments);
        pb.enable_steady_tick(Duration::from_millis(100));

        self.progress_bar = Some(pb);
    }

    /// Update progress with a completed segment
    pub fn segment_completed(&mut self, bytes: u64) {
        self.completed_segments += 1;
        self.total_bytes += bytes;

        if let Some(ref pb) = self.progress_bar {
            pb.inc(1);
            pb.set_length(self.total_segments);
        }
    }

    /// Set a message on the progress bar
    pub fn set_message(&self, msg: impl Into<String>) {
        if let Some(ref pb) = self.progress_bar {
            pb.set_message(msg.into());
        }
    }

    /// Print a line above the progress bar
    pub fn println(&self, msg: impl AsRef<str>) {
        if self.quiet {
            return;
        }

        if let Some(ref pb) = self.progress_bar {
            pb.println(msg.as_ref());
        } else {
            eprintln!("{}", msg.as_ref());
        }
    }

    /// Finish the progress bar
    pub fn finish(&self) {
        if let Some(ref pb) = self.progress_bar {
            pb.finish_with_message("Download complete");
        }
    }

    /// Finish with an error
    pub fn finish_with_error(&self, error: &str) {
        if let Some(ref pb) = self.progress_bar {
            pb.abandon_with_message(format!("Error: {}", error));
        }
    }

    /// Print playlist info
    pub fn print_playlist_info(&self, url: &str, playlist: &M3U8Playlist) {
        if self.quiet {
            return;
        }

        eprintln!("Parsing playlist: {}", url);

        let total_duration = playlist.total_duration();
        let minutes = (total_duration / 60.0) as u32;
        let seconds = (total_duration % 60.0) as u32;

        eprintln!(
            "Found {} segments ({:02}:{:02} total duration)",
            playlist.segment_count(),
            minutes,
            seconds
        );

        if playlist.is_encrypted() {
            eprintln!("Encryption: AES-128");
        }

        eprintln!();
    }

    /// Print resume info
    pub fn print_resume_info(&self, completed: usize, total: usize) {
        if self.quiet {
            return;
        }

        eprintln!(
            "Resuming download: {}/{} segments already completed",
            completed, total
        );
    }
}
