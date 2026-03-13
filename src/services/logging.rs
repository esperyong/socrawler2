//! Structured logging

use std::io::{self, Write};

/// Log level
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
}

/// Simple logger
pub struct Logger {
    level: LogLevel,
    quiet: bool,
}

impl Logger {
    /// Create a new logger
    pub fn new(quiet: bool) -> Self {
        Self {
            level: LogLevel::Info,
            quiet,
        }
    }

    /// Set the log level
    pub fn set_level(&mut self, level: LogLevel) {
        self.level = level;
    }

    /// Log a debug message
    pub fn debug(&self, msg: &str) {
        self.log(LogLevel::Debug, msg);
    }

    /// Log an info message
    pub fn info(&self, msg: &str) {
        self.log(LogLevel::Info, msg);
    }

    /// Log a warning message
    pub fn warn(&self, msg: &str) {
        self.log(LogLevel::Warn, msg);
    }

    /// Log an error message
    pub fn error(&self, msg: &str) {
        self.log(LogLevel::Error, msg);
    }

    fn log(&self, level: LogLevel, msg: &str) {
        if self.quiet && level < LogLevel::Error {
            return;
        }

        if level < self.level {
            return;
        }

        let prefix = match level {
            LogLevel::Debug => "[DEBUG]",
            LogLevel::Info => "[INFO]",
            LogLevel::Warn => "[WARN]",
            LogLevel::Error => "[ERROR]",
        };

        let _ = writeln!(io::stderr(), "{} {}", prefix, msg);
    }
}

impl Default for Logger {
    fn default() -> Self {
        Self::new(false)
    }
}
