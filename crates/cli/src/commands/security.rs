//! Security Commands
//!
//! Commands for security scanning and vulnerability detection.
//! _Requirements: 10.1, 11.1, 11.2, 11.3_

use anyhow::Result;
use clap::{Subcommand, ValueEnum};
use console::style;
use std::path::PathBuf;
use std::time::Instant;

use dx_security::cli::{
    check_threshold, exit_codes, OutputFormat as SecurityOutputFormat,
    SecurityCommand, SecurityScanner,
};
use dx_security::report::{
    BinaryFinding, MarkdownReportGenerator, ReportExporter, SecurityReport,
};
use dx_security::stream::{FindingType, Severity};

/// Output format for security results
#[derive(Clone, Copy, Debug, ValueEnum, Default)]
pub enum OutputFormat {
    /// Colored terminal output
    #[default]
    Terminal,
    /// JSON format
    Json,
    /// Markdown report
    Markdown,
    /// Binary .dxs format
    Binary,
}

impl From<OutputFormat> for SecurityOutputFormat {
    fn from(format: OutputFormat) -> Self {
        match format {
            OutputFormat::Terminal => SecurityOutputFormat::Terminal,
            OutputFormat::Json => SecurityOutputFormat::Json,
            OutputFormat::Markdown => SecurityOutputFormat::Markdown,
            OutputFormat::Binary => SecurityOutputFormat::Binary,
        }
    }
}

/// Security commands
#[derive(Subcommand, Debug)]
pub enum SecurityCommands {
    /// Scan for security vulnerabilities and secrets
    Scan {
        /// Path to scan (file or directory)
        #[arg(default_value = ".")]
        path: PathBuf,

        /// Fail if score is below threshold (0-100)
        #[arg(long)]
        fail_under: Option<u8>,

        /// Sign the report with Ed25519
        #[arg(long)]
        sign: bool,

        /// Output file path
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Output format
        #[arg(short = 'F', long, default_value = "terminal")]
        format: OutputFormat,

        /// Enable verbose output
        #[arg(short, long)]
        verbose: bool,

        /// Disable incremental scanning (rescan all files)
        #[arg(long)]
        no_incremental: bool,
    },

    /// Show security score for a project
    Score {
        /// Path to scan
        #[arg(default_value = ".")]
        path: PathBuf,
    },

    /// Verify a signed security report
    Verify {
        /// Path to .dxs report file
        report: PathBuf,

        /// Path to public key file
        #[arg(short, long)]
        key: Option<PathBuf>,
    },

    /// Generate a security report
    Report {
        /// Path to scan
        #[arg(default_value = ".")]
        path: PathBuf,

        /// Output file path
        #[arg(short, long)]
        output: PathBuf,

        /// Output format (markdown, json, binary)
        #[arg(short = 'F', long, default_value = "markdown")]
        format: OutputFormat,
    },
}

impl SecurityCommands {
    pub async fn execute(self) -> Result<()> {
        match self {
            SecurityCommands::Scan {
                path,
                fail_under,
                sign,
                output,
                format,
                verbose,
                no_incremental,
            } => {
                scan_security(path, fail_under, sign, output, format, verbose, !no_incremental)
                    .await
            }
            SecurityCommands::Score { path } => show_score(path).await,
            SecurityCommands::Verify { report, key } => verify_report(report, key).await,
            SecurityCommands::Report {
                path,
                output,
                format,
            } => generate_report(path, output, format).await,
        }
    }
}

async fn scan_security(
    path: PathBuf,
    fail_under: Option<u8>,
    _sign: bool,
    output: Option<PathBuf>,
    format: OutputFormat,
    verbose: bool,
    incremental: bool,
) -> Result<()> {
    let start = Instant::now();

    if verbose {
        println!("{} Starting security scan...", style("🔒").cyan());
        println!("  Path: {}", path.display());
        println!("  Incremental: {}", if incremental { "yes" } else { "no" });
        println!();
    }

    // Create scanner
    let mut scanner = SecurityScanner::new();

    // Create command
    let cmd = SecurityCommand::new(path.clone())
        .with_format(format.into())
        .with_verbose();

    let cmd = if incremental {
        cmd
    } else {
        cmd.without_incremental()
    };

    let cmd = if let Some(threshold) = fail_under {
        cmd.with_fail_under(threshold)
    } else {
        cmd
    };

    // Run scan
    let result = scanner.scan(&cmd)?;

    // Output results based on format
    match format {
        OutputFormat::Terminal => output_terminal(&result, verbose),
        OutputFormat::Json => output_json(&result)?,
        OutputFormat::Markdown => output_markdown(&result)?,
        OutputFormat::Binary => {
            if let Some(ref out_path) = output {
                output_binary(&result, out_path)?;
            } else {
                println!(
                    "{} Binary format requires --output path",
                    style("✗").red()
                );
                return Ok(());
            }
        }
    }

    let duration = start.elapsed();

    // Summary
    println!();
    println!(
        "{} Security Score: {}/100",
        get_score_icon(result.score),
        style(result.score).bold()
    );
    println!(
        "  {} files scanned, {} skipped",
        result.files_scanned, result.files_skipped
    );
    println!(
        "  {} secrets, {} vulnerabilities",
        result.secrets.len(),
        result.vulnerabilities.len()
    );

    if verbose {
        println!(
            "  Completed in {:.2}ms",
            duration.as_secs_f64() * 1000.0
        );
    }

    // Check threshold
    let exit_code = check_threshold(result.score, fail_under);
    if exit_code == exit_codes::SECURITY_VIOLATION {
        println!();
        println!(
            "{} Score {} is below threshold {}",
            style("✗").red(),
            result.score,
            fail_under.unwrap_or(0)
        );
        std::process::exit(exit_code);
    }

    Ok(())
}

fn output_terminal(result: &dx_security::cli::ScanResult, verbose: bool) {
    // Output secrets
    if !result.secrets.is_empty() {
        println!("{} Secrets Detected", style("🔐").red());
        println!();

        for secret in &result.secrets {
            println!(
                "  {} {}:{}",
                style(&secret.secret_type).red().bold(),
                secret.file_path.display(),
                secret.line_number
            );
            if verbose {
                println!(
                    "    Confidence: {:.0}%",
                    secret.confidence * 100.0
                );
            }
        }
        println!();
    }

    // Output vulnerabilities
    if !result.vulnerabilities.is_empty() {
        println!("{} Vulnerable Dependencies", style("⚠").yellow());
        println!();

        for vuln in &result.vulnerabilities {
            let severity_style = match vuln.severity {
                dx_security::stream::Severity::Critical => style("CRITICAL").red().bold(),
                dx_security::stream::Severity::High => style("HIGH").red(),
                dx_security::stream::Severity::Medium => style("MEDIUM").yellow(),
                dx_security::stream::Severity::Low => style("LOW").blue(),
                _ => style("INFO").dim(),
            };

            println!(
                "  {} {}@{}: {}",
                severity_style,
                vuln.package,
                vuln.version,
                vuln.description
            );
            if !vuln.cve_id.is_empty() {
                println!("    CVE: {}", vuln.cve_id);
            }
        }
        println!();
    }

    if result.secrets.is_empty() && result.vulnerabilities.is_empty() {
        println!("{} No security issues found!", style("✓").green());
    }
}

fn output_json(result: &dx_security::cli::ScanResult) -> Result<()> {
    #[derive(serde::Serialize)]
    struct JsonResult {
        score: u8,
        secrets: Vec<JsonSecret>,
        vulnerabilities: Vec<JsonVuln>,
        files_scanned: usize,
        files_skipped: usize,
        duration_ms: u64,
    }

    #[derive(serde::Serialize)]
    struct JsonSecret {
        file_path: String,
        line_number: u32,
        column: u16,
        secret_type: String,
        confidence: f32,
    }

    #[derive(serde::Serialize)]
    struct JsonVuln {
        package: String,
        version: String,
        cve_id: String,
        severity: String,
        description: String,
    }

    let json_result = JsonResult {
        score: result.score,
        secrets: result
            .secrets
            .iter()
            .map(|s| JsonSecret {
                file_path: s.file_path.display().to_string(),
                line_number: s.line_number,
                column: s.column,
                secret_type: s.secret_type.clone(),
                confidence: s.confidence,
            })
            .collect(),
        vulnerabilities: result
            .vulnerabilities
            .iter()
            .map(|v| JsonVuln {
                package: v.package.clone(),
                version: v.version.clone(),
                cve_id: v.cve_id.clone(),
                severity: format!("{:?}", v.severity),
                description: v.description.clone(),
            })
            .collect(),
        files_scanned: result.files_scanned,
        files_skipped: result.files_skipped,
        duration_ms: result.duration_ms,
    };

    println!("{}", serde_json::to_string_pretty(&json_result)?);
    Ok(())
}

fn output_markdown(result: &dx_security::cli::ScanResult) -> Result<()> {
    let report = create_security_report(result);
    let markdown = MarkdownReportGenerator::generate(&report);
    println!("{}", markdown);
    Ok(())
}

fn output_binary(result: &dx_security::cli::ScanResult, output: &PathBuf) -> Result<()> {
    let report = create_security_report(result);
    ReportExporter::export_unsigned(&report, output)?;
    println!(
        "{} Report exported to {}",
        style("✓").green(),
        output.display()
    );
    Ok(())
}

fn create_security_report(result: &dx_security::cli::ScanResult) -> SecurityReport {
    let mut report = SecurityReport::new(result.score, [0u8; 20]);
    
    for secret in &result.secrets {
        let file_hash = dx_security::report::hash_file_path(&secret.file_path);
        report.add_finding(BinaryFinding::new(
            FindingType::Secret,
            Severity::Critical,
            file_hash,
            secret.line_number,
            secret.column,
            format!("{} detected", secret.secret_type),
        ));
    }
    
    report
}

async fn show_score(path: PathBuf) -> Result<()> {
    let mut scanner = SecurityScanner::new();
    let cmd = SecurityCommand::new(path);
    let result = scanner.scan(&cmd)?;

    println!();
    println!(
        "  {} Security Score: {}/100",
        get_score_icon(result.score),
        style(result.score).bold()
    );
    println!();

    // Score breakdown
    if result.score < 100 {
        println!("  Breakdown:");
        if !result.secrets.is_empty() {
            println!(
                "    {} secrets: -{} points",
                result.secrets.len(),
                result.secrets.len() * 50
            );
        }
        let critical_count = result
            .vulnerabilities
            .iter()
            .filter(|v| matches!(v.severity, dx_security::stream::Severity::Critical))
            .count();
        let high_count = result
            .vulnerabilities
            .iter()
            .filter(|v| matches!(v.severity, dx_security::stream::Severity::High))
            .count();

        if critical_count > 0 {
            println!(
                "    {} critical CVEs: -{} points",
                critical_count,
                critical_count * 25
            );
        }
        if high_count > 0 {
            println!(
                "    {} high CVEs: -{} points",
                high_count,
                high_count * 10
            );
        }
    }

    Ok(())
}

async fn verify_report(report_path: PathBuf, _key_path: Option<PathBuf>) -> Result<()> {
    println!("{} Verifying report...", style("🔍").cyan());

    // Import the report
    match ReportExporter::import(&report_path) {
        Ok((report, signed)) => {
            println!();
            println!("{} Report loaded successfully", style("✓").green());
            println!("  Score: {}", report.header.score);
            println!("  Findings: {}", report.findings.len());

            if signed.is_some() {
                println!("  Signed: Yes");
                // TODO: Verify signature with provided key
                println!(
                    "  {} Signature verification not yet implemented",
                    style("⚠").yellow()
                );
            } else {
                println!("  Signed: No");
            }
        }
        Err(e) => {
            println!("{} Failed to load report: {}", style("✗").red(), e);
        }
    }

    Ok(())
}

async fn generate_report(path: PathBuf, output: PathBuf, format: OutputFormat) -> Result<()> {
    println!("{} Generating security report...", style("📝").cyan());

    let mut scanner = SecurityScanner::new();
    let cmd = SecurityCommand::new(path.clone());
    let result = scanner.scan(&cmd)?;

    let report = create_security_report(&result);

    match format {
        OutputFormat::Markdown => {
            MarkdownReportGenerator::export(&report, &output)?;
        }
        OutputFormat::Json => {
            let json = output_json(&result);
            // Write to file instead of stdout
            let json_str = serde_json::to_string_pretty(&serde_json::json!({
                "score": result.score,
                "secrets": result.secrets.iter().map(|s| serde_json::json!({
                    "file_path": s.file_path.display().to_string(),
                    "line_number": s.line_number,
                    "secret_type": s.secret_type,
                })).collect::<Vec<_>>(),
                "files_scanned": result.files_scanned,
            }))?;
            std::fs::write(&output, json_str)?;
        }
        OutputFormat::Binary => {
            ReportExporter::export_unsigned(&report, &output)?;
        }
        OutputFormat::Terminal => {
            println!(
                "{} Terminal format not supported for report generation",
                style("✗").red()
            );
            return Ok(());
        }
    }

    println!(
        "{} Report saved to {}",
        style("✓").green(),
        output.display()
    );

    Ok(())
}

fn get_score_icon(score: u8) -> console::StyledObject<&'static str> {
    if score >= 80 {
        style("🛡️").green()
    } else if score >= 50 {
        style("⚠️").yellow()
    } else {
        style("🚨").red()
    }
}
