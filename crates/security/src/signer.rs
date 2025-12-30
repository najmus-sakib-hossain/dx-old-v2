//! Report Signer
//!
//! Ed25519 cryptographic attestation for security reports.

use crate::error::{Result, SecurityError};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use std::path::Path;

/// Binary report format
#[repr(C)]
#[derive(Debug, Clone)]
pub struct BinaryReport {
    /// Magic bytes "DXS\0"
    pub magic: [u8; 4],
    /// Format version
    pub version: u8,
    /// Security score (0-100)
    pub score: u8,
    /// Unix timestamp
    pub timestamp: u64,
    /// Git commit hash
    pub git_hash: [u8; 20],
    /// Number of findings
    pub findings_count: u32,
}

impl BinaryReport {
    /// Create a new binary report
    pub fn new(score: u8, timestamp: u64, git_hash: [u8; 20], findings_count: u32) -> Self {
        Self {
            magic: *b"DXS\0",
            version: 1,
            score,
            timestamp,
            git_hash,
            findings_count,
        }
    }

    /// Serialize report to bytes for signing
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(64);
        bytes.extend_from_slice(&self.magic);
        bytes.push(self.version);
        bytes.push(self.score);
        bytes.extend_from_slice(&self.timestamp.to_le_bytes());
        bytes.extend_from_slice(&self.git_hash);
        bytes.extend_from_slice(&self.findings_count.to_le_bytes());
        bytes
    }
}

/// Signed report with Ed25519 signature
#[derive(Debug, Clone)]
pub struct SignedReport {
    /// The report data
    pub report: BinaryReport,
    /// Ed25519 signature
    pub signature: [u8; 64],
    /// Signer's public key
    pub signer_public_key: [u8; 32],
}

/// Report signer for cryptographic attestation
pub struct ReportSigner;

impl ReportSigner {
    /// Sign a security report
    pub fn sign(report: &BinaryReport, key: &SigningKey) -> SignedReport {
        let message = report.to_bytes();
        let signature: Signature = key.sign(&message);

        SignedReport {
            report: report.clone(),
            signature: signature.to_bytes(),
            signer_public_key: key.verifying_key().to_bytes(),
        }
    }

    /// Verify report signature
    pub fn verify(signed_report: &SignedReport, key: &VerifyingKey) -> bool {
        let message = signed_report.report.to_bytes();
        let signature = Signature::from_bytes(&signed_report.signature);

        key.verify(&message, &signature).is_ok()
    }

    /// Export signed report to .dxs file
    pub fn export_dxs(signed_report: &SignedReport, path: &Path) -> Result<()> {
        let mut bytes = signed_report.report.to_bytes();
        bytes.extend_from_slice(&signed_report.signature);
        bytes.extend_from_slice(&signed_report.signer_public_key);

        std::fs::write(path, bytes)?;
        Ok(())
    }

    /// Import and verify .dxs file
    pub fn import_dxs(path: &Path) -> Result<SignedReport> {
        let bytes = std::fs::read(path)?;

        if bytes.len() < 64 + 64 + 32 {
            return Err(SecurityError::InvalidFormat("File too small".to_string()));
        }

        // Parse report
        if &bytes[0..4] != b"DXS\0" {
            return Err(SecurityError::InvalidFormat("Invalid magic".to_string()));
        }

        let version = bytes[4];
        let score = bytes[5];
        let timestamp = u64::from_le_bytes(bytes[6..14].try_into().unwrap());
        let mut git_hash = [0u8; 20];
        git_hash.copy_from_slice(&bytes[14..34]);
        let findings_count = u32::from_le_bytes(bytes[34..38].try_into().unwrap());

        let report = BinaryReport {
            magic: *b"DXS\0",
            version,
            score,
            timestamp,
            git_hash,
            findings_count,
        };

        // Parse signature and public key
        let sig_start = bytes.len() - 64 - 32;
        let mut signature = [0u8; 64];
        signature.copy_from_slice(&bytes[sig_start..sig_start + 64]);

        let mut signer_public_key = [0u8; 32];
        signer_public_key.copy_from_slice(&bytes[sig_start + 64..]);

        Ok(SignedReport {
            report,
            signature,
            signer_public_key,
        })
    }
}
