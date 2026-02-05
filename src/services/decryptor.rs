//! AES-128 decryption for HLS segments

use crate::error::{Result, SocrawlerError};
use crate::models::EncryptionKey;
use aes::cipher::{BlockDecryptMut, KeyIvInit, block_padding::Pkcs7};

type Aes128CbcDec = cbc::Decryptor<aes::Aes128>;

/// Decryptor for AES-128-CBC encrypted segments
#[derive(Debug, Clone)]
pub struct Decryptor {
    key: [u8; 16],
    explicit_iv: Option<[u8; 16]>,
}

impl Decryptor {
    /// Create a new decryptor with a key
    pub fn new(key: [u8; 16]) -> Self {
        Self {
            key,
            explicit_iv: None,
        }
    }

    /// Create a decryptor from encryption key info
    pub fn from_encryption_key(encryption_key: &EncryptionKey) -> Result<Self> {
        let key = encryption_key
            .key_data
            .ok_or_else(|| SocrawlerError::decryption_error("Key data not loaded"))?;

        Ok(Self {
            key,
            explicit_iv: encryption_key.iv,
        })
    }

    /// Set explicit IV (from EXT-X-KEY)
    pub fn with_iv(mut self, iv: [u8; 16]) -> Self {
        self.explicit_iv = Some(iv);
        self
    }

    /// Decrypt a segment
    /// If explicit IV is set, use it. Otherwise, derive from sequence number.
    pub fn decrypt(&self, data: &[u8], sequence_number: u64) -> Result<Vec<u8>> {
        let iv = self.get_iv(sequence_number);

        let cipher = Aes128CbcDec::new(&self.key.into(), &iv.into());

        let mut buffer = data.to_vec();
        let decrypted = cipher
            .decrypt_padded_mut::<Pkcs7>(&mut buffer)
            .map_err(|e| SocrawlerError::decryption_error(format!("Decryption failed: {}", e)))?;

        Ok(decrypted.to_vec())
    }

    /// Get IV for a segment
    fn get_iv(&self, sequence_number: u64) -> [u8; 16] {
        self.explicit_iv.unwrap_or_else(|| {
            let mut iv = [0u8; 16];
            iv[8..16].copy_from_slice(&sequence_number.to_be_bytes());
            iv
        })
    }
}
