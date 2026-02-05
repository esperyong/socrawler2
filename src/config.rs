//! Configuration management

use std::env;
use std::path::PathBuf;
use std::time::Duration;

/// Application configuration from environment variables
#[derive(Debug, Clone)]
pub struct Config {
    /// Session cache directory
    pub cache_dir: PathBuf,
    /// Temporary download directory
    pub temp_dir: PathBuf,
    /// Default concurrency
    pub default_concurrency: u8,
    /// HTTP request timeout
    pub timeout: Duration,
    /// HTTP proxy URL
    pub http_proxy: Option<String>,
    /// HTTPS proxy URL
    pub https_proxy: Option<String>,
    /// Disable colored output
    pub no_color: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self::from_env()
    }
}

impl Config {
    /// Load configuration from environment variables
    pub fn from_env() -> Self {
        let cache_dir = env::var("SOCRAWLER_CACHE_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                dirs::cache_dir()
                    .unwrap_or_else(|| PathBuf::from("."))
                    .join("socrawler")
            });

        let temp_dir = env::var("SOCRAWLER_TEMP_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| env::temp_dir().join("socrawler"));

        let default_concurrency = env::var("SOCRAWLER_CONCURRENCY")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(5);

        let timeout_secs = env::var("SOCRAWLER_TIMEOUT")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(30);

        Self {
            cache_dir,
            temp_dir,
            default_concurrency,
            timeout: Duration::from_secs(timeout_secs),
            http_proxy: env::var("HTTP_PROXY").ok(),
            https_proxy: env::var("HTTPS_PROXY").ok(),
            no_color: env::var("NO_COLOR").is_ok(),
        }
    }

    /// Get the sessions directory path
    pub fn sessions_dir(&self) -> PathBuf {
        self.cache_dir.join("sessions")
    }

    /// Get a temporary directory for a specific session
    pub fn session_temp_dir(&self, session_id: &str) -> PathBuf {
        self.temp_dir.join(session_id)
    }
}
