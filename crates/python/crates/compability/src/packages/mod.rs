//! Package compatibility verification module
//!
//! This module provides functionality to verify that popular Python packages
//! work correctly with DX-Py runtime.

mod verifier;
mod import_checker;
mod compatibility_report;

pub use verifier::{PackageVerifier, VerificationResult, VerificationStatus};
pub use import_checker::{ImportChecker, ImportResult, ImportError};
pub use compatibility_report::{CompatibilityReport, PackageCompatibility, CompatibilityLevel};
