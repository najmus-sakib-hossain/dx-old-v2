//! pytest-cov integration for coverage collection
//!
//! This module provides:
//! - Coverage configuration parsing
//! - Coverage data collection interface
//! - Report format support

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// Coverage report format
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CoverageReportFormat {
    /// Terminal output
    Term,
    /// Terminal with missing lines
    TermMissing,
    /// HTML report
    Html,
    /// XML report (Cobertura format)
    Xml,
    /// JSON report
    Json,
    /// LCOV format
    Lcov,
}

impl CoverageReportFormat {
    /// Get the coverage.py report type string
    pub fn coverage_py_type(&self) -> &'static str {
        match self {
            CoverageReportFormat::Term => "term",
            CoverageReportFormat::TermMissing => "term-missing",
            CoverageReportFormat::Html => "html",
            CoverageReportFormat::Xml => "xml",
            CoverageReportFormat::Json => "json",
            CoverageReportFormat::Lcov => "lcov",
        }
    }

    /// Parse from string
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "term" => Some(CoverageReportFormat::Term),
            "term-missing" | "term_missing" => Some(CoverageReportFormat::TermMissing),
            "html" => Some(CoverageReportFormat::Html),
            "xml" => Some(CoverageReportFormat::Xml),
            "json" => Some(CoverageReportFormat::Json),
            "lcov" => Some(CoverageReportFormat::Lcov),
            _ => None,
        }
    }
}

/// Coverage configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoverageConfig {
    /// Source paths to measure coverage for
    pub source: Vec<PathBuf>,
    /// Paths to omit from coverage
    pub omit: Vec<String>,
    /// Paths to include in coverage
    pub include: Vec<String>,
    /// Report formats to generate
    pub report_formats: Vec<CoverageReportFormat>,
    /// Output directory for reports
    pub report_dir: PathBuf,
    /// Minimum coverage percentage required
    pub fail_under: Option<f64>,
    /// Whether to show missing lines in terminal output
    pub show_missing: bool,
    /// Whether to skip covered files in report
    pub skip_covered: bool,
    /// Whether to skip empty files
    pub skip_empty: bool,
    /// Branch coverage enabled
    pub branch: bool,
    /// Context to add to coverage data
    pub context: Option<String>,
}

impl Default for CoverageConfig {
    fn default() -> Self {
        Self {
            source: Vec::new(),
            omit: vec![
                "*/__pycache__/*".to_string(),
                "*/test_*".to_string(),
                "*_test.py".to_string(),
                "*/tests/*".to_string(),
            ],
            include: Vec::new(),
            report_formats: vec![CoverageReportFormat::Term],
            report_dir: PathBuf::from("htmlcov"),
            fail_under: None,
            show_missing: false,
            skip_covered: false,
            skip_empty: true,
            branch: false,
            context: None,
        }
    }
}

impl CoverageConfig {
    /// Create config from command line arguments
    pub fn from_args(args: &CoverageArgs) -> Self {
        let mut config = Self::default();
        
        if !args.cov.is_empty() {
            config.source = args.cov.iter().map(PathBuf::from).collect();
        }
        
        if !args.cov_report.is_empty() {
            config.report_formats = args.cov_report
                .iter()
                .filter_map(|s| CoverageReportFormat::from_str(s))
                .collect();
        }
        
        if let Some(fail_under) = args.cov_fail_under {
            config.fail_under = Some(fail_under);
        }
        
        config.branch = args.cov_branch;
        
        config
    }

    /// Generate coverage.py configuration
    pub fn to_coverage_rc(&self) -> String {
        let mut rc = String::from("[run]\n");
        
        if !self.source.is_empty() {
            rc.push_str(&format!(
                "source = {}\n",
                self.source.iter()
                    .map(|p| p.to_string_lossy().to_string())
                    .collect::<Vec<_>>()
                    .join(",")
            ));
        }
        
        if !self.omit.is_empty() {
            rc.push_str(&format!("omit = {}\n", self.omit.join(",")));
        }
        
        if self.branch {
            rc.push_str("branch = True\n");
        }
        
        if let Some(ref context) = self.context {
            rc.push_str(&format!("context = {}\n", context));
        }
        
        rc.push_str("\n[report]\n");
        
        if self.show_missing {
            rc.push_str("show_missing = True\n");
        }
        
        if self.skip_covered {
            rc.push_str("skip_covered = True\n");
        }
        
        if self.skip_empty {
            rc.push_str("skip_empty = True\n");
        }
        
        if let Some(fail_under) = self.fail_under {
            rc.push_str(&format!("fail_under = {}\n", fail_under));
        }
        
        rc
    }
}

/// Command line arguments for coverage
#[derive(Debug, Clone, Default)]
pub struct CoverageArgs {
    /// Paths to measure coverage for (--cov)
    pub cov: Vec<String>,
    /// Report formats (--cov-report)
    pub cov_report: Vec<String>,
    /// Minimum coverage percentage (--cov-fail-under)
    pub cov_fail_under: Option<f64>,
    /// Enable branch coverage (--cov-branch)
    pub cov_branch: bool,
    /// Append to existing coverage data (--cov-append)
    pub cov_append: bool,
    /// Configuration file (--cov-config)
    pub cov_config: Option<String>,
}

impl CoverageArgs {
    /// Parse coverage arguments from command line args
    pub fn parse(args: &[String]) -> Self {
        let mut result = Self::default();
        let mut i = 0;
        
        while i < args.len() {
            let arg = &args[i];
            
            if arg == "--cov" && i + 1 < args.len() {
                i += 1;
                result.cov.push(args[i].clone());
            } else if arg.starts_with("--cov=") {
                result.cov.push(arg[6..].to_string());
            } else if arg == "--cov-report" && i + 1 < args.len() {
                i += 1;
                result.cov_report.push(args[i].clone());
            } else if arg.starts_with("--cov-report=") {
                result.cov_report.push(arg[13..].to_string());
            } else if arg == "--cov-fail-under" && i + 1 < args.len() {
                i += 1;
                result.cov_fail_under = args[i].parse().ok();
            } else if arg.starts_with("--cov-fail-under=") {
                result.cov_fail_under = arg[17..].parse().ok();
            } else if arg == "--cov-branch" {
                result.cov_branch = true;
            } else if arg == "--cov-append" {
                result.cov_append = true;
            } else if arg == "--cov-config" && i + 1 < args.len() {
                i += 1;
                result.cov_config = Some(args[i].clone());
            } else if arg.starts_with("--cov-config=") {
                result.cov_config = Some(arg[13..].to_string());
            }
            
            i += 1;
        }
        
        result
    }

    /// Check if coverage is enabled
    pub fn is_enabled(&self) -> bool {
        !self.cov.is_empty()
    }
}

/// Coverage data for a single file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileCoverage {
    /// File path
    pub path: PathBuf,
    /// Lines that were executed
    pub executed_lines: Vec<u32>,
    /// Lines that were not executed
    pub missing_lines: Vec<u32>,
    /// Branches taken (if branch coverage enabled)
    pub branches_taken: Vec<(u32, u32)>,
    /// Branches not taken
    pub branches_missing: Vec<(u32, u32)>,
    /// Line coverage percentage
    pub line_rate: f64,
    /// Branch coverage percentage
    pub branch_rate: Option<f64>,
}

impl FileCoverage {
    /// Calculate line coverage percentage
    pub fn calculate_line_rate(&self) -> f64 {
        let total = self.executed_lines.len() + self.missing_lines.len();
        if total == 0 {
            100.0
        } else {
            (self.executed_lines.len() as f64 / total as f64) * 100.0
        }
    }

    /// Calculate branch coverage percentage
    pub fn calculate_branch_rate(&self) -> Option<f64> {
        let total = self.branches_taken.len() + self.branches_missing.len();
        if total == 0 {
            None
        } else {
            Some((self.branches_taken.len() as f64 / total as f64) * 100.0)
        }
    }
}

/// Aggregated coverage data
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CoverageData {
    /// Coverage data per file
    pub files: HashMap<PathBuf, FileCoverage>,
    /// Total line coverage percentage
    pub total_line_rate: f64,
    /// Total branch coverage percentage
    pub total_branch_rate: Option<f64>,
    /// Total lines covered
    pub lines_covered: usize,
    /// Total lines
    pub lines_total: usize,
    /// Total branches covered
    pub branches_covered: usize,
    /// Total branches
    pub branches_total: usize,
}

impl CoverageData {
    /// Calculate totals from file coverage
    pub fn calculate_totals(&mut self) {
        self.lines_covered = 0;
        self.lines_total = 0;
        self.branches_covered = 0;
        self.branches_total = 0;
        
        for file in self.files.values() {
            self.lines_covered += file.executed_lines.len();
            self.lines_total += file.executed_lines.len() + file.missing_lines.len();
            self.branches_covered += file.branches_taken.len();
            self.branches_total += file.branches_taken.len() + file.branches_missing.len();
        }
        
        self.total_line_rate = if self.lines_total == 0 {
            100.0
        } else {
            (self.lines_covered as f64 / self.lines_total as f64) * 100.0
        };
        
        self.total_branch_rate = if self.branches_total == 0 {
            None
        } else {
            Some((self.branches_covered as f64 / self.branches_total as f64) * 100.0)
        };
    }

    /// Check if coverage meets the fail_under threshold
    pub fn meets_threshold(&self, fail_under: f64) -> bool {
        self.total_line_rate >= fail_under
    }
}
