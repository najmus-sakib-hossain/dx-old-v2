//! Convert Command - Bulk conversion of files to DX format
//!
//! Converts JSON, YAML, TOML, CSV, and TOON files to the token-efficient DX format.
//!
//! ## Usage
//!
//! ```bash
//! # Convert all JSON files in current directory
//! dx convert "*.json"
//!
//! # Convert with output directory
//! dx convert "data/*.yaml" --output-dir ./dx-output
//!
//! # Dry run to see what would be converted
//! dx convert "**/*.json" --dry-run
//!
//! # Filter by specific format
//! dx convert "config/*" --format yaml
//! ```

use anyhow::{Context, Result};
use clap::Subcommand;
use console::style;
use glob::glob;
use std::fs;
use std::path::PathBuf;

use serializer::{
    convert_to_dx, json_to_dx, toml_to_dx, toon_to_dx, yaml_to_dx,
    TokenCounter, ModelType,
};

/// Convert commands for bulk file conversion to DX format
#[derive(Subcommand, Debug)]
pub enum ConvertCommands {
    /// Convert files matching a glob pattern to DX format
    Files {
        /// Glob pattern for files to convert (e.g., "*.json", "data/**/*.yaml")
        pattern: String,

        /// Output directory for converted files (default: same directory as input)
        #[arg(short, long)]
        output_dir: Option<PathBuf>,

        /// Show what would be converted without actually converting
        #[arg(long)]
        dry_run: bool,

        /// Filter by input format (json, yaml, toml, csv, toon)
        #[arg(short, long)]
        format: Option<String>,

        /// Overwrite existing .dx files
        #[arg(long)]
        overwrite: bool,

        /// Show verbose output
        #[arg(short, long)]
        verbose: bool,
    },
}

/// Result of a single file conversion
#[derive(Debug)]
pub struct ConversionResult {
    pub input_file: PathBuf,
    pub output_file: PathBuf,
    pub input_format: String,
    pub input_tokens: usize,
    pub output_tokens: usize,
    pub savings_percent: f64,
    pub success: bool,
    pub error: Option<String>,
}

/// Summary of bulk conversion
#[derive(Debug, Default)]
pub struct ConversionSummary {
    pub total_files: usize,
    pub success_count: usize,
    pub failure_count: usize,
    pub skipped_count: usize,
    pub total_input_tokens: usize,
    pub total_output_tokens: usize,
    pub results: Vec<ConversionResult>,
}

impl ConversionSummary {
    pub fn average_savings(&self) -> f64 {
        if self.total_input_tokens > 0 {
            ((self.total_input_tokens as f64 - self.total_output_tokens as f64)
                / self.total_input_tokens as f64)
                * 100.0
        } else {
            0.0
        }
    }
}

impl ConvertCommands {
    pub async fn execute(self) -> Result<()> {
        match self {
            ConvertCommands::Files {
                pattern,
                output_dir,
                dry_run,
                format,
                overwrite,
                verbose,
            } => {
                convert_files(&pattern, output_dir.as_ref(), dry_run, format.as_deref(), overwrite, verbose).await
            }
        }
    }
}

/// Detect file format from extension
fn detect_format(path: &PathBuf) -> Option<String> {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_lowercase())
        .and_then(|ext| match ext.as_str() {
            "json" => Some("json".to_string()),
            "yaml" | "yml" => Some("yaml".to_string()),
            "toml" => Some("toml".to_string()),
            "csv" => Some("csv".to_string()),
            "toon" => Some("toon".to_string()),
            _ => None,
        })
}

/// Check if format matches filter
fn matches_format_filter(detected: &str, filter: Option<&str>) -> bool {
    match filter {
        None => true,
        Some(f) => {
            let f_lower = f.to_lowercase();
            detected == f_lower || (detected == "yml" && f_lower == "yaml")
        }
    }
}

/// Convert a single file to DX format
fn convert_single_file(
    input_path: &PathBuf,
    output_dir: Option<&PathBuf>,
    overwrite: bool,
) -> ConversionResult {
    let format = detect_format(input_path).unwrap_or_else(|| "unknown".to_string());
    
    // Determine output path
    let output_path = if let Some(dir) = output_dir {
        let file_stem = input_path.file_stem().unwrap_or_default();
        dir.join(format!("{}.dx", file_stem.to_string_lossy()))
    } else {
        input_path.with_extension("dx")
    };

    // Check if output exists and overwrite is not set
    if output_path.exists() && !overwrite {
        return ConversionResult {
            input_file: input_path.clone(),
            output_file: output_path,
            input_format: format,
            input_tokens: 0,
            output_tokens: 0,
            savings_percent: 0.0,
            success: false,
            error: Some("Output file exists (use --overwrite to replace)".to_string()),
        };
    }

    // Read input file
    let content = match fs::read_to_string(input_path) {
        Ok(c) => c,
        Err(e) => {
            return ConversionResult {
                input_file: input_path.clone(),
                output_file: output_path,
                input_format: format,
                input_tokens: 0,
                output_tokens: 0,
                savings_percent: 0.0,
                success: false,
                error: Some(format!("Failed to read file: {}", e)),
            };
        }
    };

    // Convert to DX format
    let dx_content = match convert_to_dx(&content, &format) {
        Ok(dx) => dx,
        Err(e) => {
            return ConversionResult {
                input_file: input_path.clone(),
                output_file: output_path,
                input_format: format,
                input_tokens: 0,
                output_tokens: 0,
                savings_percent: 0.0,
                success: false,
                error: Some(format!("Conversion failed: {}", e)),
            };
        }
    };

    // Count tokens
    let counter = TokenCounter::new();
    let input_tokens = counter.count(&content, ModelType::Gpt4o).count;
    let output_tokens = counter.count(&dx_content, ModelType::Gpt4o).count;
    let savings_percent = if input_tokens > 0 {
        ((input_tokens as f64 - output_tokens as f64) / input_tokens as f64) * 100.0
    } else {
        0.0
    };

    // Write output file
    if let Err(e) = fs::write(&output_path, &dx_content) {
        return ConversionResult {
            input_file: input_path.clone(),
            output_file: output_path,
            input_format: format,
            input_tokens,
            output_tokens,
            savings_percent,
            success: false,
            error: Some(format!("Failed to write output: {}", e)),
        };
    }

    ConversionResult {
        input_file: input_path.clone(),
        output_file: output_path,
        input_format: format,
        input_tokens,
        output_tokens,
        savings_percent,
        success: true,
        error: None,
    }
}

/// Convert files matching a glob pattern
async fn convert_files(
    pattern: &str,
    output_dir: Option<&PathBuf>,
    dry_run: bool,
    format_filter: Option<&str>,
    overwrite: bool,
    verbose: bool,
) -> Result<()> {
    println!(
        "{} {} files matching '{}'...",
        style("⚙").cyan(),
        if dry_run { "Scanning" } else { "Converting" },
        style(pattern).cyan()
    );

    // Create output directory if specified
    if let Some(dir) = output_dir {
        if !dry_run {
            fs::create_dir_all(dir)
                .with_context(|| format!("Failed to create output directory: {}", dir.display()))?;
        }
    }

    // Find matching files
    let paths: Vec<PathBuf> = glob(pattern)
        .with_context(|| format!("Invalid glob pattern: {}", pattern))?
        .filter_map(|entry| entry.ok())
        .filter(|path| path.is_file())
        .filter(|path| {
            if let Some(format) = detect_format(path) {
                matches_format_filter(&format, format_filter)
            } else {
                false
            }
        })
        .collect();

    if paths.is_empty() {
        println!(
            "{} No files found matching pattern '{}'",
            style("ℹ").blue(),
            pattern
        );
        if let Some(filter) = format_filter {
            println!("  (filtered by format: {})", filter);
        }
        return Ok(());
    }

    println!("  Found {} files to convert", paths.len());
    println!();

    let mut summary = ConversionSummary::default();
    summary.total_files = paths.len();

    for path in &paths {
        let format = detect_format(path).unwrap_or_else(|| "unknown".to_string());
        
        if dry_run {
            let output_path = if let Some(dir) = output_dir {
                let file_stem = path.file_stem().unwrap_or_default();
                dir.join(format!("{}.dx", file_stem.to_string_lossy()))
            } else {
                path.with_extension("dx")
            };

            println!(
                "  {} {} → {}",
                style("→").dim(),
                style(path.display()).cyan(),
                style(output_path.display()).green()
            );
            summary.success_count += 1;
        } else {
            let result = convert_single_file(path, output_dir, overwrite);
            
            if result.success {
                summary.success_count += 1;
                summary.total_input_tokens += result.input_tokens;
                summary.total_output_tokens += result.output_tokens;

                if verbose {
                    println!(
                        "  {} {} → {} ({} → {} tokens, {:.1}% savings)",
                        style("✓").green(),
                        style(path.display()).cyan(),
                        style(result.output_file.display()).green(),
                        result.input_tokens,
                        result.output_tokens,
                        result.savings_percent
                    );
                } else {
                    println!(
                        "  {} {} ({:.1}% savings)",
                        style("✓").green(),
                        style(path.display()).cyan(),
                        result.savings_percent
                    );
                }
            } else {
                summary.failure_count += 1;
                println!(
                    "  {} {} - {}",
                    style("✗").red(),
                    style(path.display()).cyan(),
                    result.error.as_deref().unwrap_or("Unknown error")
                );
            }

            summary.results.push(result);
        }
    }

    // Print summary
    println!();
    println!("{} Conversion Summary", style("📊").cyan());
    println!("  {}", "─".repeat(40));
    
    if dry_run {
        println!(
            "  {} {} files would be converted",
            style("ℹ").blue(),
            summary.total_files
        );
        println!("  Run without --dry-run to perform conversion");
    } else {
        println!(
            "  Total files:     {}",
            summary.total_files
        );
        println!(
            "  {} Successful:     {}",
            style("✓").green(),
            summary.success_count
        );
        
        if summary.failure_count > 0 {
            println!(
                "  {} Failed:         {}",
                style("✗").red(),
                summary.failure_count
            );
        }

        if summary.total_input_tokens > 0 {
            println!();
            println!(
                "  Input tokens:    {}",
                summary.total_input_tokens
            );
            println!(
                "  Output tokens:   {}",
                summary.total_output_tokens
            );
            println!(
                "  {} Total savings:   {:.1}%",
                style("💰").yellow(),
                summary.average_savings()
            );
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_format() {
        assert_eq!(detect_format(&PathBuf::from("test.json")), Some("json".to_string()));
        assert_eq!(detect_format(&PathBuf::from("test.yaml")), Some("yaml".to_string()));
        assert_eq!(detect_format(&PathBuf::from("test.yml")), Some("yaml".to_string()));
        assert_eq!(detect_format(&PathBuf::from("test.toml")), Some("toml".to_string()));
        assert_eq!(detect_format(&PathBuf::from("test.csv")), Some("csv".to_string()));
        assert_eq!(detect_format(&PathBuf::from("test.toon")), Some("toon".to_string()));
        assert_eq!(detect_format(&PathBuf::from("test.txt")), None);
        assert_eq!(detect_format(&PathBuf::from("test")), None);
    }

    #[test]
    fn test_matches_format_filter() {
        assert!(matches_format_filter("json", None));
        assert!(matches_format_filter("json", Some("json")));
        assert!(matches_format_filter("yaml", Some("yaml")));
        assert!(matches_format_filter("yml", Some("yaml")));
        assert!(!matches_format_filter("json", Some("yaml")));
        assert!(!matches_format_filter("toml", Some("json")));
    }
}
