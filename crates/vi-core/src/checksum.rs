//! Streaming SHA-256 helpers and verification reports.

use crate::error::{Result, ViError};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

/// Hash a byte slice and return lowercase hexadecimal.
pub fn sha256_bytes(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

/// Hash a file in 64 KiB chunks without loading it into memory.
pub fn sha256_file(path: &Path) -> Result<String> {
    let file = File::open(path).map_err(|e| ViError::io(path, e))?;
    let mut reader = BufReader::with_capacity(64 * 1024, file);
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = reader.read(&mut buffer).map_err(|e| ViError::io(path, e))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hex::encode(hasher.finalize()))
}

/// Normalize a hex digest (trim + lowercase) before comparing.
pub fn normalize_digest(value: &str) -> String {
    value.trim().to_ascii_lowercase()
}

/// Check a file against an expected digest; returns an error on missing file
/// or checksum mismatch.
pub fn verify_file(path: &Path, expected: &str) -> Result<()> {
    let expected = normalize_digest(expected);
    let actual = sha256_file(path)?;
    if actual == expected {
        Ok(())
    } else {
        Err(ViError::ChecksumMismatch {
            path: path.to_path_buf(),
            expected,
            actual,
        })
    }
}

/// Return true when a string looks like a SHA-256 hex digest.
pub fn is_valid_sha256_hex(value: &str) -> bool {
    value.len() == 64 && value.chars().all(|c| c.is_ascii_hexdigit())
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FileMismatch {
    pub path: String,
    pub expected: String,
    pub actual: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct VerificationSummary {
    pub total: usize,
    pub matched: usize,
    pub missing: Vec<String>,
    pub mismatched: Vec<FileMismatch>,
}

impl VerificationSummary {
    pub fn ok(&self) -> bool {
        self.missing.is_empty() && self.mismatched.is_empty() && self.total == self.matched
    }

    pub fn record(&mut self, relative: &str, expected: &str, path: &Path) -> Result<()> {
        self.total += 1;
        if !path.is_file() {
            self.missing.push(relative.to_string());
            return Ok(());
        }
        let actual = sha256_file(path)?;
        if normalize_digest(expected) == actual {
            self.matched += 1;
        } else {
            self.mismatched.push(FileMismatch {
                path: relative.to_string(),
                expected: normalize_digest(expected),
                actual,
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_sha256_vectors() {
        assert_eq!(
            sha256_bytes(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_bytes(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn file_hash_matches_bytes_hash() {
        let path = std::env::temp_dir().join(format!("vi-sha-{}.bin", std::process::id()));
        std::fs::write(&path, vec![42u8; 200_000]).unwrap();
        let file_hash = sha256_file(&path).unwrap();
        let bytes_hash = sha256_bytes(&vec![42u8; 200_000]);
        assert_eq!(file_hash, bytes_hash);
        verify_file(&path, &file_hash).unwrap();
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn hex_validation() {
        assert!(is_valid_sha256_hex(&"a".repeat(64)));
        assert!(!is_valid_sha256_hex(&"g".repeat(64)));
        assert!(!is_valid_sha256_hex("abc"));
    }

    #[test]
    fn summary_tracks_missing_and_mismatches() {
        let dir = std::env::temp_dir().join(format!("vi-summary-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("x.bin");
        std::fs::write(&path, b"hello").unwrap();
        let mut summary = VerificationSummary::default();
        summary.record("x.bin", &sha256_bytes(b"hello"), &path).unwrap();
        summary
            .record("missing.bin", &"0".repeat(64), &dir.join("missing.bin"))
            .unwrap();
        summary.record("x.bin", &sha256_bytes(b"wrong"), &path).unwrap();
        assert!(!summary.ok());
        assert_eq!(summary.total, 3);
        assert_eq!(summary.matched, 1);
        assert_eq!(summary.missing, vec!["missing.bin"]);
        assert_eq!(summary.mismatched.len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
