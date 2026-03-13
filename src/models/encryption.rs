//! Encryption data models

use serde::{Deserialize, Serialize};

/// Encryption key information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptionKey {
    /// Encryption method
    pub method: EncryptionMethod,
    /// Key URI
    pub uri: String,
    /// Initialization vector (16 bytes)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iv: Option<[u8; 16]>,
    /// Actual key data (populated at runtime)
    #[serde(skip)]
    pub key_data: Option<[u8; 16]>,
}

/// Encryption method
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "SCREAMING-KEBAB-CASE")]
pub enum EncryptionMethod {
    /// No encryption
    #[default]
    None,
    /// AES-128-CBC encryption
    #[serde(rename = "AES-128")]
    Aes128,
    /// SAMPLE-AES (not supported)
    #[serde(rename = "SAMPLE-AES")]
    SampleAes,
}

impl EncryptionKey {
    /// Create a new AES-128 encryption key
    pub fn new_aes128(uri: String, iv: Option<[u8; 16]>) -> Self {
        Self {
            method: EncryptionMethod::Aes128,
            uri,
            iv,
            key_data: None,
        }
    }

    /// Check if key data has been loaded
    pub fn is_loaded(&self) -> bool {
        self.key_data.is_some()
    }

    /// Set the key data
    pub fn set_key_data(&mut self, key: [u8; 16]) {
        self.key_data = Some(key);
    }

    /// Get IV for a specific segment sequence number
    /// If explicit IV is set, use that. Otherwise, derive from sequence number.
    pub fn get_iv(&self, sequence_number: u64) -> [u8; 16] {
        self.iv.unwrap_or_else(|| {
            let mut iv = [0u8; 16];
            iv[8..16].copy_from_slice(&sequence_number.to_be_bytes());
            iv
        })
    }
}

impl EncryptionMethod {
    /// Check if this method is supported
    pub fn is_supported(&self) -> bool {
        matches!(self, Self::None | Self::Aes128)
    }
}
