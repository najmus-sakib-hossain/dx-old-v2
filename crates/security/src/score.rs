//! Security Score Calculator
//!
//! Computes deterministic security scores (0-100) based on scan findings.

use crate::signer::{BinaryReport, ReportSigner, SignedReport};
use ed25519_dalek::{SigningKey, VerifyingKey};
use serde::{Deserialize, Serialize};

/// Security scan findings used for score calculation
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScanFindings {
    /// Number of critical CVEs detected
    pub critical_cves: u32,
    /// Number of high-severity CVEs detected
    pub high_cves: u32,
    /// Number of medium-severity CVEs detected
    pub medium_cves: u32,
    /// Number of low-severity CVEs detected
    pub low_cves: u32,
    /// Number of leaked secrets detected
    pub secrets_leaked: u32,
    /// Whether binary inoculation is active
    pub binary_inoculation_active: bool,
    /// Whether supply chain XOR verification passed
    pub supply_chain_xor_verified: bool,
}

/// Cryptographically signed security score
#[derive(Debug, Clone)]
pub struct SecurityScore {
    /// Score value (0-100)
    pub score: u8,
    /// Unix timestamp
    pub timestamp: u64,
    /// Git commit hash
    pub git_hash: [u8; 20],
    /// Ed25519 signature
    pub signature: [u8; 64],
}

const CRITICAL_CVE_PENALTY: i32 = 25;
const HIGH_CVE_PENALTY: i32 = 10;
const SECRET_PENALTY: i32 = 50;
const INOCULATION_BONUS: i32 = 5;
const XOR_VERIFIED_BONUS: i32 = 5;


/// Calculate security score from findings
///
/// Formula: clamp(100 - (critical * 25) - (high * 10) - (secrets * 50) + bonuses, 0, 100)
pub fn calculate_score(findings: &ScanFindings) -> u8 {
    let mut score: i32 = 100;

    score -= (findings.critical_cves as i32) * CRITICAL_CVE_PENALTY;
    score -= (findings.high_cves as i32) * HIGH_CVE_PENALTY;
    score -= (findings.secrets_leaked as i32) * SECRET_PENALTY;

    if findings.binary_inoculation_active {
        score += INOCULATION_BONUS;
    }
    if findings.supply_chain_xor_verified {
        score += XOR_VERIFIED_BONUS;
    }

    score.clamp(0, 100) as u8
}

/// Sign a security score with Ed25519
pub fn sign_score(
    score: u8,
    git_hash: [u8; 20],
    findings_count: u32,
    key: &SigningKey,
) -> SecurityScore {
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let report = BinaryReport::new(score, timestamp, git_hash, findings_count);
    let signed = ReportSigner::sign(&report, key);

    SecurityScore {
        score,
        timestamp,
        git_hash,
        signature: signed.signature,
    }
}

/// Verify a signed security score
pub fn verify_score(score: &SecurityScore, findings_count: u32, key: &VerifyingKey) -> bool {
    let report = BinaryReport::new(score.score, score.timestamp, score.git_hash, findings_count);
    let signed = SignedReport {
        report,
        signature: score.signature,
        signer_public_key: key.to_bytes(),
    };

    ReportSigner::verify(&signed, key)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_perfect_score() {
        let findings = ScanFindings::default();
        assert_eq!(calculate_score(&findings), 100);
    }

    #[test]
    fn test_critical_cve_penalty() {
        let findings = ScanFindings {
            critical_cves: 1,
            ..Default::default()
        };
        assert_eq!(calculate_score(&findings), 75);
    }

    #[test]
    fn test_high_cve_penalty() {
        let findings = ScanFindings {
            high_cves: 1,
            ..Default::default()
        };
        assert_eq!(calculate_score(&findings), 90);
    }

    #[test]
    fn test_secret_penalty() {
        let findings = ScanFindings {
            secrets_leaked: 1,
            ..Default::default()
        };
        assert_eq!(calculate_score(&findings), 50);
    }

    #[test]
    fn test_bonuses() {
        let findings = ScanFindings {
            binary_inoculation_active: true,
            supply_chain_xor_verified: true,
            ..Default::default()
        };
        assert_eq!(calculate_score(&findings), 100);
    }

    #[test]
    fn test_score_clamps_to_zero() {
        let findings = ScanFindings {
            critical_cves: 10,
            ..Default::default()
        };
        assert_eq!(calculate_score(&findings), 0);
    }

    #[test]
    fn test_combined_penalties_and_bonuses() {
        let findings = ScanFindings {
            critical_cves: 2,
            high_cves: 3,
            binary_inoculation_active: true,
            supply_chain_xor_verified: true,
            ..Default::default()
        };
        assert_eq!(calculate_score(&findings), 30);
    }
}
