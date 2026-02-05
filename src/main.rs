#![allow(dead_code)]

use anyhow::Result;
use clap::Parser;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use tokio::sync::mpsc;

mod cli;
mod config;
mod error;
mod models;
mod services;

use cli::{Args, ExitCode as AppExitCode};
use config::Config;
use error::SocrawlerError;
use models::{DownloadSession, M3U8Playlist, SessionState};
use services::{
    Decryptor, Downloader, HttpClient, Merger, Parser as M3U8Parser, ProgressDisplay,
    downloader::DownloadUpdate,
};

/// Global flag for graceful shutdown
static INTERRUPTED: AtomicBool = AtomicBool::new(false);

#[tokio::main]
async fn main() -> ExitCode {
    // Parse CLI arguments
    let args = Args::parse();

    // Set up Ctrl+C handler
    let _ = ctrlc_handler();

    // Run main workflow
    match run(args).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(code) => ExitCode::from(code as u8),
    }
}

fn ctrlc_handler() -> Result<(), ctrlc::Error> {
    ctrlc::set_handler(move || {
        if INTERRUPTED.load(Ordering::SeqCst) {
            // Second Ctrl+C, force exit
            std::process::exit(130);
        }
        INTERRUPTED.store(true, Ordering::SeqCst);
        eprintln!("\nInterrupted. Saving progress...");
    })
}

async fn run(args: Args) -> Result<(), i32> {
    let config = Config::from_env();

    // Create HTTP client
    let mut http_client = HttpClient::new(&config).map_err(|e| {
        print_error(&args, &e);
        AppExitCode::NetworkError.code()
    })?;

    // Add custom headers
    if let Err(e) = http_client.add_headers_from_strings(&args.headers) {
        print_error(&args, &e);
        return Err(AppExitCode::InvalidArguments.code());
    }

    // Create progress display
    let mut progress = ProgressDisplay::new(args.quiet);

    // Check if we should resume
    let session_manager = services::session::SessionManager::new(config.clone());
    let session = if !args.no_resume {
        match session_manager
            .load_by_params(&args.url, &args.output)
            .await
        {
            Ok(Some(mut existing_session)) if existing_session.is_resumable() => {
                // Validate the session
                let _ = session_manager.validate(&mut existing_session).await;
                let completed = existing_session.playlist.completed_count();
                let total = existing_session.playlist.segment_count();

                if completed > 0 {
                    progress.print_resume_info(completed, total);
                }

                existing_session.resume();
                Some(existing_session)
            }
            _ => None,
        }
    } else {
        None
    };

    // Fetch and parse playlist if no existing session
    let playlist = if let Some(ref s) = session {
        s.playlist.clone()
    } else {
        // Fetch playlist
        let content = http_client.get_text(&args.url).await.map_err(|e| {
            print_error(&args, &e);
            AppExitCode::NetworkError.code()
        })?;

        // Parse playlist
        let mut playlist = M3U8Parser::parse(&content, &args.url).map_err(|e| {
            print_error(&args, &e);
            AppExitCode::ParseError.code()
        })?;

        // Handle master playlist
        if playlist.is_master {
            let variant = select_variant(&playlist, &args.quality).ok_or_else(|| {
                print_error(
                    &args,
                    &SocrawlerError::parse_error("No suitable variant found"),
                );
                AppExitCode::ParseError.code()
            })?;

            // Fetch the variant playlist
            let variant_content = http_client.get_text(&variant.uri).await.map_err(|e| {
                print_error(&args, &e);
                AppExitCode::NetworkError.code()
            })?;

            playlist = M3U8Parser::parse(&variant_content, &variant.uri).map_err(|e| {
                print_error(&args, &e);
                AppExitCode::ParseError.code()
            })?;
        }

        progress.print_playlist_info(&args.url, &playlist);
        playlist
    };

    // Create or update session
    let mut session = session
        .unwrap_or_else(|| DownloadSession::new(args.url.clone(), args.output.clone(), playlist));

    // Check if output file exists and download is already complete
    if args.output.exists() && !args.overwrite && session.playlist.is_complete() {
        // Already complete, nothing to do
        print_success(&args, &session);
        return Ok(());
    }
    // If output exists but download incomplete, we'll overwrite during merge

    // Initialize progress bar
    let resumed_count = session.playlist.completed_count();
    progress.init(&session.playlist, resumed_count);

    // Create downloader
    let mut downloader = Downloader::new(http_client.clone(), config.clone(), args.concurrency);

    // Handle encryption
    if let Some(ref encryption) = session.playlist.encryption {
        if !encryption.method.is_supported() {
            let error = SocrawlerError::decryption_error(format!(
                "Unsupported encryption method: {:?}",
                encryption.method
            ));
            print_error(&args, &error);
            return Err(AppExitCode::DecryptionError.code());
        }

        if encryption.method != models::EncryptionMethod::None {
            // Fetch encryption key
            let key_data = http_client.get_bytes(&encryption.uri).await.map_err(|e| {
                print_error(&args, &e);
                AppExitCode::NetworkError.code()
            })?;

            if key_data.len() != 16 {
                let error = SocrawlerError::decryption_error("Invalid key length");
                print_error(&args, &error);
                return Err(AppExitCode::DecryptionError.code());
            }

            let mut key: [u8; 16] = [0; 16];
            key.copy_from_slice(&key_data);

            let decryptor = Decryptor::new(key);
            let decryptor = if let Some(iv) = encryption.iv {
                decryptor.with_iv(iv)
            } else {
                decryptor
            };

            downloader = downloader.with_decryptor(decryptor);
        }
    }

    // Create progress channel
    let (tx, mut rx) = mpsc::channel::<DownloadUpdate>(100);

    // Spawn progress handler
    let progress_handle = tokio::spawn(async move {
        while let Some(update) = rx.recv().await {
            match update {
                DownloadUpdate::Completed { size, .. } => {
                    progress.segment_completed(size);
                }
                DownloadUpdate::Failed { index, error } => {
                    progress.println(format!("Segment {} failed: {}", index, error));
                }
                DownloadUpdate::Finished => {
                    progress.finish();
                }
                _ => {}
            }

            // Check for interruption
            if INTERRUPTED.load(Ordering::SeqCst) {
                break;
            }
        }
    });

    // Download segments
    let download_result = downloader
        .download_playlist(&mut session.playlist, &session.id, Some(tx))
        .await;

    // Wait for progress handler to finish
    let _ = progress_handle.await;

    // Save session state
    if INTERRUPTED.load(Ordering::SeqCst) {
        session.pause();
        let _ = session_manager.save(&session).await;
        return Err(AppExitCode::Interrupted.code());
    }

    if let Err(e) = download_result {
        session.fail();
        let _ = session_manager.save(&session).await;
        print_error(&args, &e);
        return Err(AppExitCode::GeneralError.code());
    }

    // Check for partial failure
    let failed_count = session.playlist.failed_count();
    if failed_count > 0 {
        session.state = SessionState::Paused; // Allow retry
        let _ = session_manager.save(&session).await;
        print_partial(&args, &session);
        return Err(AppExitCode::PartialFailure.code());
    }

    // Merge segments
    let merge_result = Merger::merge(&session.playlist, &args.output).await;

    match merge_result {
        Ok(_size) => {
            session.complete();

            // Clean up temporary files
            let temp_dir = config.session_temp_dir(&session.id);
            let _ = Merger::cleanup_session_dir(&temp_dir).await;

            // Delete session file
            let _ = session_manager.delete(&session.id).await;

            print_success(&args, &session);
            Ok(())
        }
        Err(e) => {
            session.fail();
            let _ = session_manager.save(&session).await;
            print_error(&args, &e);
            Err(AppExitCode::IoError.code())
        }
    }
}

fn select_variant<'a>(playlist: &'a M3U8Playlist, quality: &str) -> Option<&'a models::Variant> {
    if playlist.variants.is_empty() {
        return None;
    }

    match quality.to_lowercase().as_str() {
        "best" => playlist.variants.iter().max_by_key(|v| v.bandwidth),
        "worst" => playlist.variants.iter().min_by_key(|v| v.bandwidth),
        q => {
            // Try to parse as resolution (e.g., "720p", "1080p")
            let height: Option<u32> = q.trim_end_matches('p').parse().ok();

            if let Some(target_height) = height {
                playlist
                    .variants
                    .iter()
                    .filter(|v| v.resolution.map(|(_, h)| h) == Some(target_height))
                    .max_by_key(|v| v.bandwidth)
                    .or_else(|| playlist.variants.iter().max_by_key(|v| v.bandwidth))
            } else {
                playlist.variants.iter().max_by_key(|v| v.bandwidth)
            }
        }
    }
}

fn print_error(args: &Args, error: &(dyn std::error::Error + 'static)) {
    if args.json {
        let response = cli::output::ErrorResponse::new(
            error_code(error),
            error.to_string(),
            Some(args.url.clone()),
        );
        println!("{}", serde_json::to_string_pretty(&response).unwrap());
    } else {
        eprintln!("Error: {}", error);
        eprintln!("  URL: {}", args.url);
        eprintln!();
        eprintln!("Use --help for usage information");
    }
}

fn print_success(args: &Args, session: &DownloadSession) {
    if args.json {
        let response = cli::output::SuccessResponse::new(
            args.output.display().to_string(),
            session.playlist.total_duration() as u64,
            session
                .playlist
                .segments
                .iter()
                .filter_map(|s| s.byte_size)
                .sum(),
            session.playlist.segment_count() as u32,
            (session.updated_at - session.created_at).num_seconds() as u64,
        );
        println!("{}", serde_json::to_string_pretty(&response).unwrap());
    } else {
        let duration = session.playlist.total_duration();
        let minutes = (duration / 60.0) as u32;
        let seconds = (duration % 60.0) as u32;

        let size_bytes: u64 = session
            .playlist
            .segments
            .iter()
            .filter_map(|s| s.byte_size)
            .sum();
        let size_mb = size_bytes as f64 / (1024.0 * 1024.0);

        println!("Download complete: {}", args.output.display());
        println!("  Duration: {:02}:{:02}", minutes, seconds);
        println!("  Size: {:.1} MB", size_mb);
    }
}

fn print_partial(args: &Args, session: &DownloadSession) {
    let failed: Vec<_> = session
        .playlist
        .segments
        .iter()
        .filter(|s| s.is_failed())
        .map(|s| cli::output::FailedSegment {
            index: s.index,
            url: s.uri.clone(),
            error: s.error.clone().unwrap_or_default(),
        })
        .collect();

    if args.json {
        let response = cli::output::PartialResponse {
            status: "partial",
            output_path: args.output.display().to_string(),
            duration_seconds: session.playlist.total_duration() as u64,
            file_size_bytes: session
                .playlist
                .segments
                .iter()
                .filter_map(|s| s.byte_size)
                .sum(),
            segments: cli::output::SegmentStats {
                total: session.playlist.segment_count() as u32,
                completed: session.playlist.completed_count() as u32,
                failed: session.playlist.failed_count() as u32,
            },
            failed_segments: failed,
            download_time_seconds: (session.updated_at - session.created_at).num_seconds() as u64,
        };
        println!("{}", serde_json::to_string_pretty(&response).unwrap());
    } else {
        eprintln!(
            "Partial download: {}/{} segments completed",
            session.playlist.completed_count(),
            session.playlist.segment_count()
        );
        for f in &failed {
            eprintln!("  Failed: segment {} - {}", f.index, f.error);
        }
        eprintln!();
        eprintln!("Run the same command again to retry failed segments.");
    }
}

fn error_code(error: &(dyn std::error::Error + 'static)) -> &'static str {
    if let Some(e) = error.downcast_ref::<SocrawlerError>() {
        e.error_code()
    } else {
        "UNKNOWN_ERROR"
    }
}
