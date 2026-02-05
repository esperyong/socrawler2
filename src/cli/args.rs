//! CLI argument definitions

use clap::Parser;
use std::path::PathBuf;

/// M3U8 video downloader with resume support and AES-128 decryption
#[derive(Parser, Debug)]
#[command(name = "socrawler")]
#[command(author, version, about, long_about = None)]
pub struct Args {
    /// M3U8 playlist URL to download
    #[arg(required = true)]
    pub url: String,

    /// Output file path (supports .mp4 and .ts formats)
    #[arg(short, long, default_value = "video.mp4")]
    pub output: PathBuf,

    /// Number of concurrent downloads (1-50)
    #[arg(short, long, default_value_t = 5, value_parser = clap::value_parser!(u8).range(1..=50))]
    pub concurrency: u8,

    /// Custom HTTP header (can be repeated)
    #[arg(short = 'H', long = "header", action = clap::ArgAction::Append)]
    pub headers: Vec<String>,

    /// Suppress progress output
    #[arg(short, long)]
    pub quiet: bool,

    /// Quality selection: best, worst, or resolution like 1080p
    #[arg(long, default_value = "best")]
    pub quality: String,

    /// Overwrite output file if exists
    #[arg(long)]
    pub overwrite: bool,

    /// Start fresh, ignore existing session
    #[arg(long)]
    pub no_resume: bool,

    /// Output result as JSON to stdout
    #[arg(long)]
    pub json: bool,
}

impl Args {
    pub fn parse_args() -> Self {
        Self::parse()
    }
}
