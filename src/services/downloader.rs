//! Parallel segment downloader

use crate::config::Config;
use crate::error::{Result, SocrawlerError};
use crate::models::M3U8Playlist;
use crate::services::{Decryptor, HttpClient};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::fs;
use tokio::sync::{Semaphore, mpsc};

/// Maximum retry attempts per segment
const MAX_RETRIES: u32 = 3;

/// Parallel downloader for M3U8 segments
pub struct Downloader {
    http_client: Arc<HttpClient>,
    config: Config,
    concurrency: u8,
    decryptor: Option<Decryptor>,
}

/// Download progress update
#[derive(Debug, Clone)]
pub enum DownloadUpdate {
    /// Segment started downloading
    Started { index: u32 },
    /// Segment completed
    Completed { index: u32, size: u64 },
    /// Segment failed
    Failed { index: u32, error: String },
    /// All downloads finished
    Finished,
}

impl Downloader {
    /// Create a new downloader
    pub fn new(http_client: HttpClient, config: Config, concurrency: u8) -> Self {
        Self {
            http_client: Arc::new(http_client),
            config,
            concurrency,
            decryptor: None,
        }
    }

    /// Set decryptor for encrypted content
    pub fn with_decryptor(mut self, decryptor: Decryptor) -> Self {
        self.decryptor = Some(decryptor);
        self
    }

    /// Download all pending segments in the playlist
    pub async fn download_playlist(
        &self,
        playlist: &mut M3U8Playlist,
        session_id: &str,
        progress_tx: Option<mpsc::Sender<DownloadUpdate>>,
    ) -> Result<()> {
        let temp_dir = self.config.session_temp_dir(session_id);
        fs::create_dir_all(&temp_dir).await?;

        let semaphore = Arc::new(Semaphore::new(self.concurrency as usize));
        let mut handles = Vec::new();

        for segment in playlist.segments.iter_mut() {
            if !segment.is_pending() {
                continue;
            }

            let permit = semaphore.clone().acquire_owned().await.unwrap();
            let http_client = self.http_client.clone();
            let temp_dir = temp_dir.clone();
            let decryptor = self.decryptor.clone();
            let segment_index = segment.index;
            let segment_uri = segment.uri.clone();
            let progress_tx = progress_tx.clone();
            let media_sequence = playlist.media_sequence;

            segment.set_downloading();

            let handle = tokio::spawn(async move {
                let _permit = permit;

                if let Some(ref tx) = progress_tx {
                    let _ = tx
                        .send(DownloadUpdate::Started {
                            index: segment_index,
                        })
                        .await;
                }

                let result = Self::download_segment(
                    &http_client,
                    &segment_uri,
                    segment_index,
                    &temp_dir,
                    decryptor.as_ref(),
                    media_sequence,
                )
                .await;

                match result {
                    Ok((path, size)) => {
                        if let Some(ref tx) = progress_tx {
                            let _ = tx
                                .send(DownloadUpdate::Completed {
                                    index: segment_index,
                                    size,
                                })
                                .await;
                        }
                        Ok((segment_index, path, size))
                    }
                    Err(e) => {
                        if let Some(ref tx) = progress_tx {
                            let _ = tx
                                .send(DownloadUpdate::Failed {
                                    index: segment_index,
                                    error: e.to_string(),
                                })
                                .await;
                        }
                        Err((segment_index, e.to_string()))
                    }
                }
            });

            handles.push(handle);
        }

        // Collect results and update segment statuses
        for handle in handles {
            match handle.await {
                Ok(Ok((index, path, size))) => {
                    if let Some(segment) = playlist.segments.get_mut(index as usize) {
                        segment.set_completed(path, size);
                    }
                }
                Ok(Err((index, error))) => {
                    if let Some(segment) = playlist.segments.get_mut(index as usize) {
                        segment.set_failed(error);
                    }
                }
                Err(e) => {
                    // Task panicked
                    eprintln!("Download task panicked: {}", e);
                }
            }
        }

        if let Some(ref tx) = progress_tx {
            let _ = tx.send(DownloadUpdate::Finished).await;
        }

        Ok(())
    }

    /// Download a single segment with retry logic
    async fn download_segment(
        http_client: &HttpClient,
        url: &str,
        index: u32,
        temp_dir: &Path,
        decryptor: Option<&Decryptor>,
        media_sequence: u64,
    ) -> Result<(PathBuf, u64)> {
        for attempt in 0..MAX_RETRIES {
            match Self::try_download_segment(
                http_client,
                url,
                index,
                temp_dir,
                decryptor,
                media_sequence,
            )
            .await
            {
                Ok(result) => return Ok(result),
                Err(_) => {
                    if attempt < MAX_RETRIES - 1 {
                        // Wait before retry with exponential backoff
                        let delay = std::time::Duration::from_millis(500 * 2u64.pow(attempt));
                        tokio::time::sleep(delay).await;
                    }
                }
            }
        }

        Err(SocrawlerError::SegmentError {
            url: url.to_string(),
            retries: MAX_RETRIES,
        })
    }

    /// Try to download a segment once
    async fn try_download_segment(
        http_client: &HttpClient,
        url: &str,
        index: u32,
        temp_dir: &Path,
        decryptor: Option<&Decryptor>,
        media_sequence: u64,
    ) -> Result<(PathBuf, u64)> {
        let mut data = http_client.get_bytes(url).await?;

        // Decrypt if needed
        if let Some(decryptor) = decryptor {
            let sequence_number = media_sequence + index as u64;
            data = decryptor.decrypt(&data, sequence_number)?;
        }

        let file_path = temp_dir.join(format!("{}.ts", index));
        fs::write(&file_path, &data).await?;

        Ok((file_path, data.len() as u64))
    }

    /// Check available disk space
    #[allow(dead_code)]
    pub async fn check_disk_space(&self, _path: &PathBuf, _required_bytes: u64) -> Result<bool> {
        // TODO: Implement disk space check
        // For now, assume we have enough space
        Ok(true)
    }
}
