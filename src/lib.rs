//! socrawler - M3U8 video downloader
//!
//! A Rust library and CLI tool for downloading M3U8/HLS video streams.
//! Features:
//! - Parallel segment downloading
//! - Resume interrupted downloads
//! - AES-128 decryption support

#![allow(dead_code)]

pub mod cli;
pub mod config;
pub mod error;
pub mod models;
pub mod services;

pub use error::{Result, SocrawlerError};
