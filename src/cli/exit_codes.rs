//! Exit code definitions for CLI

/// Exit codes matching contracts/cli.md
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum ExitCode {
    /// Download completed successfully
    Success = 0,
    /// Unspecified error
    GeneralError = 1,
    /// Invalid command-line arguments
    InvalidArguments = 2,
    /// Failed to fetch URL
    NetworkError = 3,
    /// Invalid M3U8 format
    ParseError = 4,
    /// Failed to decrypt segments
    DecryptionError = 5,
    /// File system error
    IoError = 6,
    /// Some segments failed (output may be incomplete)
    PartialFailure = 7,
    /// User cancelled (Ctrl+C)
    Interrupted = 130,
}

impl ExitCode {
    pub fn code(self) -> i32 {
        self as i32
    }
}

impl From<ExitCode> for i32 {
    fn from(code: ExitCode) -> Self {
        code.code()
    }
}
