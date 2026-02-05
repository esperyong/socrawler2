//! JSON output formatting for CLI

use serde::Serialize;

/// Success response for JSON output
#[derive(Debug, Serialize)]
pub struct SuccessResponse {
    pub status: &'static str,
    pub output_path: String,
    pub duration_seconds: u64,
    pub file_size_bytes: u64,
    pub segments: SegmentStats,
    pub download_time_seconds: u64,
    pub average_speed_bytes_per_second: u64,
}

/// Partial success response with failed segments
#[derive(Debug, Serialize)]
pub struct PartialResponse {
    pub status: &'static str,
    pub output_path: String,
    pub duration_seconds: u64,
    pub file_size_bytes: u64,
    pub segments: SegmentStats,
    pub failed_segments: Vec<FailedSegment>,
    pub download_time_seconds: u64,
}

/// Error response for JSON output
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub status: &'static str,
    pub error: ErrorDetail,
}

/// Segment statistics
#[derive(Debug, Serialize)]
pub struct SegmentStats {
    pub total: u32,
    pub completed: u32,
    pub failed: u32,
}

/// Information about a failed segment
#[derive(Debug, Serialize)]
pub struct FailedSegment {
    pub index: u32,
    pub url: String,
    pub error: String,
}

/// Error details
#[derive(Debug, Serialize)]
pub struct ErrorDetail {
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

impl SuccessResponse {
    pub fn new(
        output_path: String,
        duration_seconds: u64,
        file_size_bytes: u64,
        total_segments: u32,
        download_time_seconds: u64,
    ) -> Self {
        let average_speed = if download_time_seconds > 0 {
            file_size_bytes / download_time_seconds
        } else {
            file_size_bytes
        };

        Self {
            status: "success",
            output_path,
            duration_seconds,
            file_size_bytes,
            segments: SegmentStats {
                total: total_segments,
                completed: total_segments,
                failed: 0,
            },
            download_time_seconds,
            average_speed_bytes_per_second: average_speed,
        }
    }
}

impl ErrorResponse {
    pub fn new(code: impl Into<String>, message: impl Into<String>, url: Option<String>) -> Self {
        Self {
            status: "error",
            error: ErrorDetail {
                code: code.into(),
                message: message.into(),
                url,
            },
        }
    }
}
