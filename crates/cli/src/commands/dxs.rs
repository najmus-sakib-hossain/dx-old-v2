//! DXS (DX Serializer) Commands
//!
//! Commands for working with DX Serializer format - the token-efficient
//! data serialization format optimized for Humans, LLMs, AND Machines.
//!
//! ## Three Formats
//!
//! | Format | Extension | Use Case |
//! |--------|-----------|----------|
//! | **LLM** | .dxs, .dsr | Token-efficient, stored on disk |
//! | **Human** | .dxs.human | Readable, shown in editors |
//! | **Machine** | .dxs.machine | Binary, runtime performance |
//!
//! ## Features
//!
//! - `dx dxs convert` - Convert JSON/YAML/TOML/CSV to DX format
//! - `dx dxs tokens` - Show token count comparison
//! - `dx dxs benchmark` - Run multi-tokenizer benchmarks
//! - `dx dxs validate` - Validate DX syntax
//! - `dx dxs format` - Format DX files (human/llm/machine)
//! - `dx dxs cache` - Generate cache files in .dx/serializer/
//! - `dx dxs init` - Initialize DX Serializer in repository

use anyhow::{Context, Result};
use clap::Subcommand;
use console::style;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::time::Instant;

use serializer::{
    convert_to_dx, document_to_human, document_to_machine, encode, format_human, llm_to_document,
    parse, ModelType, TokenCounter,
};

/// DXS (DX Serializer) commands
#[derive(Subcommand, Debug)]
pub enum DxsCommands {
    /// Convert files to DX format (JSON, YAML, TOML, CSV, TOON)
    Convert {
        /// Input file
        input: PathBuf,

        /// Output file (optional, defaults to stdout)
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Input format (auto-detect if not specified)
        #[arg(short, long)]
        format: Option<String>,

        /// Output format: llm, human, machine
        #[arg(long, default_value = "llm")]
        to: String,
    },

    /// Show token count comparison (DX vs original format)
    Tokens {
        /// Input file
        input: PathBuf,

        /// Show detailed breakdown by model
        #[arg(short, long)]
        detailed: bool,

        /// Compare with specific format (json, yaml, toml)
        #[arg(short, long)]
        compare: Option<String>,
    },

    /// Validate DX syntax and report errors
    Validate {
        /// Input file to validate
        input: PathBuf,

        /// Show verbose output
        #[arg(short, long)]
        verbose: bool,
    },

    /// Format DX files (convert between human/llm/machine formats)
    Format {
        /// Input file
        input: PathBuf,

        /// Output file (optional, defaults to stdout)
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Output format: human, llm, machine
        #[arg(short, long, default_value = "human")]
        format: String,
    },

    /// Run multi-tokenizer benchmarks
    Benchmark {
        /// Input file or directory
        input: PathBuf,

        /// Output format: markdown, json, ascii
        #[arg(short, long, default_value = "ascii")]
        output: String,

        /// Output file (stdout if omitted)
        #[arg(short = 'f', long)]
        file: Option<PathBuf>,

        /// Models to benchmark (comma-separated)
        /// Options: gpt4o, o1, gpt4, claude, gemini
        #[arg(short, long)]
        models: Option<String>,
    },

    /// Analyze token efficiency across formats
    Analyze {
        /// Input file or directory
        input: PathBuf,

        /// Show per-file breakdown
        #[arg(short, long)]
        detailed: bool,
    },

    /// Initialize DX Serializer in repository
    Init {
        /// Configure at user level (global)
        #[arg(long)]
        global: bool,
    },

    /// Generate cache files in .dx/serializer/
    Cache {
        /// Input file or directory
        input: PathBuf,

        /// Force regeneration even if cache exists
        #[arg(short, long)]
        force: bool,
    },

    /// Show DX Serializer status
    Status,
}

impl DxsCommands {
    pub async fn execute(self) -> Result<()> {
        match self {
            DxsCommands::Convert {
                input,
                output,
                format,
                to,
            } => convert_file(&input, output.as_ref(), format.as_deref(), &to).await,
            DxsCommands::Tokens {
                input,
                detailed,
                compare,
            } => show_tokens(&input, detailed, compare.as_deref()).await,
            DxsCommands::Validate { input, verbose } => validate_file(&input, verbose).await,
            DxsCommands::Format {
                input,
                output,
                format,
            } => format_file(&input, output.as_ref(), &format).await,
            DxsCommands::Benchmark {
                input,
                output,
                file,
                models,
            } => run_benchmark(&input, &output, file.as_ref(), models.as_deref()).await,
            DxsCommands::Analyze { input, detailed } => analyze_efficiency(&input, detailed).await,
            DxsCommands::Init { global } => run_init(global).await,
            DxsCommands::Cache { input, force } => generate_cache(&input, force).await,
            DxsCommands::Status => run_status().await,
        }
    }
}

// ============================================================================
// Convert Command
// ============================================================================

async fn convert_file(
    input: &PathBuf,
    output: Option<&PathBuf>,
    format: Option<&str>,
    to: &str,
) -> Result<()> {
    let content = fs::read_to_string(input)
        .with_context(|| format!("Failed to read input file: {}", input.display()))?;

    // Detect or use specified format
    let input_format = format
        .map(|s| s.to_string())
        .unwrap_or_else(|| detect_format_from_extension(input));

    println!(
        "{} Converting {} ({})...",
        style("[*]").cyan(),
        style(input.display()).cyan(),
        input_format
    );

    // Convert to DX format
    let dx_content = convert_to_dx(&content, &input_format)
        .map_err(|e| anyhow::anyhow!("Failed to convert from {} format: {}", input_format, e))?;

    // Apply output format transformation
    let result = match to.to_lowercase().as_str() {
        "llm" => dx_content,
        "human" => {
            let parsed = parse(dx_content.as_bytes())
                .map_err(|e| anyhow::anyhow!("Failed to parse DX: {}", e))?;
            format_human(&parsed).map_err(|e| anyhow::anyhow!("Failed to format: {}", e))?
        }
        "machine" | "binary" => {
            if let Some(out_path) = output {
                let parsed = parse(dx_content.as_bytes())
                    .map_err(|e| anyhow::anyhow!("Failed to parse DX: {}", e))?;
                let encoded =
                    encode(&parsed).map_err(|e| anyhow::anyhow!("Failed to encode: {}", e))?;
                fs::write(out_path, &encoded)
                    .with_context(|| format!("Failed to write: {}", out_path.display()))?;
                println!(
                    "{} Written {} bytes to {}",
                    style("[OK]").green(),
                    encoded.len(),
                    style(out_path.display()).cyan()
                );
                return Ok(());
            } else {
                return Err(anyhow::anyhow!("Binary format requires --output file"));
            }
        }
        _ => {
            return Err(anyhow::anyhow!("Unknown output format: {}. Use: llm, human, machine", to))
        }
    };

    // Output result
    if let Some(out_path) = output {
        fs::write(out_path, &result)
            .with_context(|| format!("Failed to write: {}", out_path.display()))?;
        println!("{} Written to {}", style("[OK]").green(), style(out_path.display()).cyan());
    } else {
        println!();
        println!("{}", result);
    }

    // Show token savings
    let counter = TokenCounter::new();
    let original_tokens = counter.count(&content, ModelType::Gpt4o).count;
    let dx_tokens = counter.count(&result, ModelType::Gpt4o).count;
    let savings = calculate_savings(original_tokens, dx_tokens);

    println!();
    println!(
        "  {} -> {} tokens ({} saved)",
        original_tokens,
        dx_tokens,
        style(format!("{:.1}%", savings)).green()
    );

    Ok(())
}

// ============================================================================
// Tokens Command
// ============================================================================

async fn show_tokens(input: &PathBuf, detailed: bool, compare: Option<&str>) -> Result<()> {
    let content = fs::read_to_string(input)
        .with_context(|| format!("Failed to read input file: {}", input.display()))?;

    println!(
        "{} Analyzing tokens in {}...",
        style("[*]").cyan(),
        style(input.display()).cyan()
    );

    let counter = TokenCounter::new();

    // Detect if input is already DX format
    let is_dx = input.extension().map(|e| e == "dx" || e == "dxs").unwrap_or(false);

    let (original_content, dx_content) = if is_dx {
        // Already DX, compare with JSON equivalent
        let _compare_fmt = compare.unwrap_or("json");
        let json_equiv = estimate_json_equivalent(&content);
        (json_equiv, content.clone())
    } else {
        // Convert to DX
        let format = compare
            .map(|s| s.to_string())
            .unwrap_or_else(|| detect_format_from_extension(input));
        let dx = convert_to_dx(&content, &format)
            .map_err(|e| anyhow::anyhow!("Failed to convert to DX: {}", e))?;
        (content.clone(), dx)
    };

    println!();
    println!("  {} Token Comparison", style("[#]").cyan());
    println!();

    if detailed {
        // Show all models
        print_token_table_header();

        let models = vec![
            ModelType::Gpt4o,
            ModelType::O1,
            ModelType::Gpt4,
            ModelType::ClaudeSonnet4,
            ModelType::Gemini3,
        ];

        for model in models {
            let orig = counter.count(&original_content, model).count;
            let dx = counter.count(&dx_content, model).count;
            let savings = calculate_savings(orig, dx);
            print_token_row(&model.to_string(), orig, dx, savings);
        }

        print_token_table_footer();
    } else {
        // Show summary (GPT-4o only)
        let orig = counter.count(&original_content, ModelType::Gpt4o).count;
        let dx = counter.count(&dx_content, ModelType::Gpt4o).count;
        let savings = calculate_savings(orig, dx);

        println!("  {:<20} {:>10}", style("Format").bold(), style("Tokens").bold());
        println!("  {}", "-".repeat(32));
        println!("  {:<20} {:>10}", "Original", orig);
        println!("  {:<20} {:>10}", "DX format", dx);
        println!("  {}", "-".repeat(32));

        let savings_style = if savings > 0.0 {
            style(format!("{:.1}%", savings)).green()
        } else {
            style(format!("{:.1}%", savings)).red()
        };
        println!("  {:<20} {:>10}", "Token savings", savings_style);
    }

    Ok(())
}

// ============================================================================
// Validate Command
// ============================================================================

async fn validate_file(input: &PathBuf, verbose: bool) -> Result<()> {
    let content = fs::read(input)
        .with_context(|| format!("Failed to read input file: {}", input.display()))?;

    println!("{} Validating {}...", style("[*]").cyan(), style(input.display()).cyan());

    match parse(&content) {
        Ok(parsed) => {
            println!("{} Valid DX document", style("[OK]").green());

            if verbose {
                println!();
                println!("  Document statistics:");
                println!("    Size: {} bytes", content.len());

                // Count elements
                let encoded = encode(&parsed).unwrap_or_default();
                println!("    Encoded size: {} bytes", encoded.len());
            }

            Ok(())
        }
        Err(err) => {
            println!("{} Validation failed", style("[ERR]").red());
            println!();
            println!("  Error: {}", err);
            Err(anyhow::anyhow!("Validation failed"))
        }
    }
}

// ============================================================================
// Format Command
// ============================================================================

async fn format_file(input: &PathBuf, output: Option<&PathBuf>, format: &str) -> Result<()> {
    let content = fs::read(input)
        .with_context(|| format!("Failed to read input file: {}", input.display()))?;

    println!("{} Formatting {}...", style("[*]").cyan(), style(input.display()).cyan());

    let parsed = parse(&content).map_err(|e| anyhow::anyhow!("Failed to parse DX: {}", e))?;

    let result = match format.to_lowercase().as_str() {
        "human" => format_human(&parsed).map_err(|e| anyhow::anyhow!("Failed to format: {}", e))?,
        "llm" => encode(&parsed)
            .map(|bytes| String::from_utf8_lossy(&bytes).to_string())
            .map_err(|e| anyhow::anyhow!("Failed to encode: {}", e))?,
        "machine" | "binary" => {
            if let Some(out_path) = output {
                let encoded =
                    encode(&parsed).map_err(|e| anyhow::anyhow!("Failed to encode: {}", e))?;
                fs::write(out_path, &encoded)
                    .with_context(|| format!("Failed to write: {}", out_path.display()))?;
                println!(
                    "{} Written {} bytes to {}",
                    style("[OK]").green(),
                    encoded.len(),
                    style(out_path.display()).cyan()
                );
                return Ok(());
            } else {
                return Err(anyhow::anyhow!("Binary format requires --output file"));
            }
        }
        _ => return Err(anyhow::anyhow!("Unknown format: {}. Use: human, llm, machine", format)),
    };

    if let Some(out_path) = output {
        fs::write(out_path, &result)
            .with_context(|| format!("Failed to write: {}", out_path.display()))?;
        println!("{} Formatted to {}", style("[OK]").green(), style(out_path.display()).cyan());
    } else {
        println!();
        println!("{}", result);
    }

    Ok(())
}

// ============================================================================
// Benchmark Command
// ============================================================================

async fn run_benchmark(
    input: &PathBuf,
    output_format: &str,
    output_file: Option<&PathBuf>,
    models_filter: Option<&str>,
) -> Result<()> {
    println!("{} Running DX Serializer Benchmark", style("[#]").cyan());
    println!();

    // Parse models filter
    let models: Vec<ModelType> = if let Some(filter) = models_filter {
        filter.split(',').filter_map(|s| parse_model_type(s.trim())).collect()
    } else {
        vec![
            ModelType::Gpt4o,
            ModelType::O1,
            ModelType::ClaudeSonnet4,
            ModelType::Gemini3,
        ]
    };

    if models.is_empty() {
        return Err(anyhow::anyhow!("No valid models specified"));
    }

    println!(
        "  Models: {}",
        models.iter().map(|m| m.to_string()).collect::<Vec<_>>().join(", ")
    );

    // Collect files
    let files = collect_files(input)?;
    println!("  Files: {}", files.len());
    println!();

    let counter = TokenCounter::new();
    let start = Instant::now();

    // Run benchmarks
    let mut results: Vec<BenchmarkResult> = Vec::new();

    for (name, content) in &files {
        let format = detect_format_from_content(content);
        let dx_content = match convert_to_dx(content, &format) {
            Ok(dx) => dx,
            Err(_) => continue,
        };

        let mut model_results = HashMap::new();
        for model in &models {
            let orig = counter.count(content, *model).count;
            let dx = counter.count(&dx_content, *model).count;
            model_results.insert(*model, (orig, dx));
        }

        results.push(BenchmarkResult {
            name: name.clone(),
            format: format.clone(),
            model_results,
        });
    }

    let elapsed = start.elapsed();

    // Generate report
    let report = match output_format.to_lowercase().as_str() {
        "json" => generate_json_report(&results, &models),
        "markdown" | "md" => generate_markdown_report(&results, &models),
        "ascii" | _ => generate_ascii_report(&results, &models),
    };

    // Output
    if let Some(out_path) = output_file {
        fs::write(out_path, &report)
            .with_context(|| format!("Failed to write: {}", out_path.display()))?;
        println!(
            "{} Report written to {}",
            style("[OK]").green(),
            style(out_path.display()).cyan()
        );
    } else {
        println!("{}", report);
    }

    println!();
    println!("  Completed in {:.2}ms", elapsed.as_secs_f64() * 1000.0);

    Ok(())
}
// ============================================================================
// Analyze Command
// ============================================================================

async fn analyze_efficiency(input: &PathBuf, detailed: bool) -> Result<()> {
    println!("{} Analyzing token efficiency...", style("[*]").cyan());
    println!();

    let files = collect_files(input)?;
    let counter = TokenCounter::new();

    let mut total_original = 0;
    let mut total_dx = 0;
    let mut file_results = Vec::new();

    for (name, content) in &files {
        let format = detect_format_from_content(content);
        let dx_content = match convert_to_dx(content, &format) {
            Ok(dx) => dx,
            Err(_) => continue,
        };

        let orig = counter.count(content, ModelType::Gpt4o).count;
        let dx = counter.count(&dx_content, ModelType::Gpt4o).count;

        total_original += orig;
        total_dx += dx;

        if detailed {
            let savings = calculate_savings(orig, dx);
            file_results.push((name.clone(), format, orig, dx, savings));
        }
    }

    if detailed {
        println!("  {} Per-File Analysis", style("[#]").cyan());
        println!();
        println!(
            "  {:<30} {:<8} {:>8} {:>8} {:>10}",
            style("File").bold(),
            style("Format").bold(),
            style("Original").bold(),
            style("DX").bold(),
            style("Savings").bold()
        );
        println!("  {}", "-".repeat(70));

        for (name, format, orig, dx, savings) in &file_results {
            let savings_style = if *savings > 0.0 {
                style(format!("{:.1}%", savings)).green()
            } else {
                style(format!("{:.1}%", savings)).red()
            };

            let short_name = if name.len() > 28 {
                format!("...{}", &name[name.len() - 25..])
            } else {
                name.clone()
            };

            println!(
                "  {:<30} {:<8} {:>8} {:>8} {:>10}",
                short_name, format, orig, dx, savings_style
            );
        }
        println!("  {}", "-".repeat(70));
    }

    let total_savings = calculate_savings(total_original, total_dx);

    println!("  {} Summary", style("[#]").cyan());
    println!("  Files analyzed: {}", files.len());
    println!("  Total tokens (original): {}", total_original);
    println!("  Total tokens (DX): {}", total_dx);
    println!(
        "  Total savings: {} ({:.1}%)",
        total_original - total_dx,
        style(format!("{:.1}%", total_savings)).green()
    );

    Ok(())
}

// ============================================================================
// Helper Functions
// ============================================================================

fn detect_format_from_extension(path: &PathBuf) -> String {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| match ext.to_lowercase().as_str() {
            "json" => "json",
            "yaml" | "yml" => "yaml",
            "toml" => "toml",
            "csv" => "csv",
            "toon" => "toon",
            "dx" | "dxs" => "dx",
            _ => "unknown",
        })
        .unwrap_or("unknown")
        .to_string()
}

fn detect_format_from_content(content: &str) -> String {
    let trimmed = content.trim();

    if trimmed.starts_with('{') || trimmed.starts_with('[') {
        "json".to_string()
    } else if trimmed.contains("---") || trimmed.contains(": ") {
        "yaml".to_string()
    } else if trimmed.contains(" = ") || trimmed.contains("[") {
        "toml".to_string()
    } else if trimmed.contains(',') && trimmed.lines().count() > 1 {
        "csv".to_string()
    } else {
        "unknown".to_string()
    }
}

fn estimate_json_equivalent(dx_content: &str) -> String {
    // Simple estimation - convert DX back to JSON-like structure
    // This is a rough approximation for comparison
    format!("{{\n  \"data\": \"{}\"\n}}", dx_content.replace('\n', "\\n"))
}

fn calculate_savings(original: usize, dx: usize) -> f64 {
    if original > 0 {
        ((original as f64 - dx as f64) / original as f64) * 100.0
    } else {
        0.0
    }
}

fn parse_model_type(s: &str) -> Option<ModelType> {
    match s.to_lowercase().as_str() {
        "gpt4o" | "gpt-4o" => Some(ModelType::Gpt4o),
        "o1" => Some(ModelType::O1),
        "gpt4" | "gpt-4" => Some(ModelType::Gpt4),
        "claude" | "sonnet" => Some(ModelType::ClaudeSonnet4),
        "gemini" | "gemini3" => Some(ModelType::Gemini3),
        _ => None,
    }
}

fn collect_files(path: &PathBuf) -> Result<Vec<(String, String)>> {
    let mut files = Vec::new();

    if path.is_file() {
        let content = fs::read_to_string(path)
            .with_context(|| format!("Failed to read: {}", path.display()))?;
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("input").to_string();
        files.push((name, content));
    } else if path.is_dir() {
        collect_files_recursive(path, path, &mut files)?;
    }

    Ok(files)
}

fn collect_files_recursive(
    root: &PathBuf,
    current: &PathBuf,
    files: &mut Vec<(String, String)>,
) -> Result<()> {
    if let Ok(entries) = fs::read_dir(current) {
        for entry in entries.flatten() {
            let path = entry.path();

            if path.is_dir() {
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if !name.starts_with('.') && name != "node_modules" && name != "target" {
                    collect_files_recursive(root, &path, files)?;
                }
            } else if path.is_file() {
                if let Some(ext) = path.extension() {
                    let ext_str = ext.to_str().unwrap_or("");
                    if matches!(ext_str, "json" | "yaml" | "yml" | "toml" | "csv" | "dx" | "dxs") {
                        if let Ok(content) = fs::read_to_string(&path) {
                            let relative = path.strip_prefix(root).unwrap_or(&path);
                            let name = relative.to_string_lossy().to_string();
                            files.push((name, content));
                        }
                    }
                }
            }
        }
    }
    Ok(())
}
// ============================================================================
// Progress Bar and Table Formatting
// ============================================================================

fn print_token_table_header() {
    println!(
        "  {:<15} {:>10} {:>10} {:>12}",
        style("Model").bold(),
        style("Original").bold(),
        style("DX").bold(),
        style("Savings").bold()
    );
    println!("  {}", "-".repeat(50));
}

fn print_token_row(model: &str, original: usize, dx: usize, savings: f64) {
    let savings_style = if savings > 0.0 {
        style(format!("{:.1}%", savings)).green()
    } else {
        style(format!("{:.1}%", savings)).red()
    };

    println!("  {:<15} {:>10} {:>10} {:>12}", model, original, dx, savings_style);
}

fn print_token_table_footer() {
    println!("  {}", "-".repeat(50));
}

#[allow(dead_code)]
fn print_progress_bar(current: usize, total: usize, width: usize) {
    let progress = if total > 0 {
        current * width / total
    } else {
        0
    };
    let bar = "#".repeat(progress) + &"-".repeat(width - progress);
    print!("\r  [{}] {}/{}", bar, current, total);
    io::stdout().flush().unwrap();
}

// ============================================================================
// Benchmark Result Types
// ============================================================================

#[derive(Debug)]
struct BenchmarkResult {
    name: String,
    format: String,
    model_results: HashMap<ModelType, (usize, usize)>, // (original, dx)
}

// ============================================================================
// Report Generation
// ============================================================================

fn generate_ascii_report(results: &[BenchmarkResult], models: &[ModelType]) -> String {
    let mut report = String::new();

    report.push_str(&format!("{}\n", style("DX Serializer Benchmark Results").bold()));
    report.push_str(&format!("{}\n\n", "=".repeat(50)));

    // Summary table
    report.push_str("SUMMARY BY MODEL\n");
    report.push_str(&format!(
        "{:<15} {:>10} {:>10} {:>12}\n",
        "Model", "Avg Orig", "Avg DX", "Avg Savings"
    ));
    report.push_str(&format!("{}\n", "-".repeat(50)));

    for model in models {
        let mut total_orig = 0;
        let mut total_dx = 0;
        let mut count = 0;

        for result in results {
            if let Some((orig, dx)) = result.model_results.get(model) {
                total_orig += orig;
                total_dx += dx;
                count += 1;
            }
        }

        if count > 0 {
            let avg_orig = total_orig / count;
            let avg_dx = total_dx / count;
            let avg_savings = calculate_savings(total_orig, total_dx);

            report.push_str(&format!(
                "{:<15} {:>10} {:>10} {:>11.1}%\n",
                model.to_string(),
                avg_orig,
                avg_dx,
                avg_savings
            ));
        }
    }

    report.push_str(&format!("{}\n\n", "-".repeat(50)));

    // Per-file breakdown (first 10 files)
    report.push_str("PER-FILE BREAKDOWN (Top 10)\n");
    report.push_str(&format!(
        "{:<25} {:<8} {:>8} {:>8} {:>10}\n",
        "File", "Format", "Original", "DX", "Savings"
    ));
    report.push_str(&format!("{}\n", "-".repeat(62)));

    for result in results.iter().take(10) {
        if let Some((orig, dx)) = result.model_results.get(&ModelType::Gpt4o) {
            let savings = calculate_savings(*orig, *dx);
            let short_name = if result.name.len() > 23 {
                format!("...{}", &result.name[result.name.len() - 20..])
            } else {
                result.name.clone()
            };

            report.push_str(&format!(
                "{:<25} {:<8} {:>8} {:>8} {:>9.1}%\n",
                short_name, result.format, orig, dx, savings
            ));
        }
    }

    if results.len() > 10 {
        report.push_str(&format!("... and {} more files\n", results.len() - 10));
    }

    report
}

fn generate_markdown_report(results: &[BenchmarkResult], models: &[ModelType]) -> String {
    let mut report = String::new();

    report.push_str("# DX Serializer Benchmark Results\n\n");

    // Summary
    report.push_str("## Summary by Model\n\n");
    report.push_str("| Model | Avg Original | Avg DX | Avg Savings |\n");
    report.push_str("|-------|--------------|--------|-------------|\n");

    for model in models {
        let mut total_orig = 0;
        let mut total_dx = 0;
        let mut count = 0;

        for result in results {
            if let Some((orig, dx)) = result.model_results.get(model) {
                total_orig += orig;
                total_dx += dx;
                count += 1;
            }
        }

        if count > 0 {
            let avg_orig = total_orig / count;
            let avg_dx = total_dx / count;
            let avg_savings = calculate_savings(total_orig, total_dx);

            report.push_str(&format!(
                "| {} | {} | {} | {:.1}% |\n",
                model.to_string(),
                avg_orig,
                avg_dx,
                avg_savings
            ));
        }
    }

    // Per-file results
    report.push_str("\n## Per-File Results\n\n");
    report.push_str("| File | Format | Original | DX | Savings |\n");
    report.push_str("|------|--------|----------|----|---------|\n");

    for result in results {
        if let Some((orig, dx)) = result.model_results.get(&ModelType::Gpt4o) {
            let savings = calculate_savings(*orig, *dx);
            report.push_str(&format!(
                "| {} | {} | {} | {} | {:.1}% |\n",
                result.name, result.format, orig, dx, savings
            ));
        }
    }

    report
}

fn generate_json_report(results: &[BenchmarkResult], models: &[ModelType]) -> String {
    use serde_json::{json, Value};

    let mut model_summaries = serde_json::Map::new();

    for model in models {
        let mut total_orig = 0;
        let mut total_dx = 0;
        let mut count = 0;

        for result in results {
            if let Some((orig, dx)) = result.model_results.get(model) {
                total_orig += orig;
                total_dx += dx;
                count += 1;
            }
        }

        if count > 0 {
            let avg_orig = total_orig / count;
            let avg_dx = total_dx / count;
            let avg_savings = calculate_savings(total_orig, total_dx);

            model_summaries.insert(
                model.to_string(),
                json!({
                    "average_original": avg_orig,
                    "average_dx": avg_dx,
                    "average_savings_percent": avg_savings,
                    "total_files": count
                }),
            );
        }
    }

    let file_results: Vec<Value> = results
        .iter()
        .map(|result| {
            let mut model_data = serde_json::Map::new();
            for (model, (orig, dx)) in &result.model_results {
                model_data.insert(
                    model.to_string(),
                    json!({
                        "original": orig,
                        "dx": dx,
                        "savings_percent": calculate_savings(*orig, *dx)
                    }),
                );
            }

            json!({
                "name": result.name,
                "format": result.format,
                "models": model_data
            })
        })
        .collect();

    let report = json!({
        "summary": model_summaries,
        "files": file_results,
        "total_files": results.len()
    });

    serde_json::to_string_pretty(&report).unwrap_or_default()
}

// ============================================================================
// Init Command
// ============================================================================

async fn run_init(global: bool) -> Result<()> {
    let cwd = env::current_dir().context("Failed to get current directory")?;

    println!(
        "{} Initializing DX Serializer{}...",
        style("[*]").cyan(),
        if global { " (global)" } else { "" }
    );

    // Create .dx/serializer directory
    let dx_dir = cwd.join(".dx");
    let serializer_dir = dx_dir.join("serializer");

    fs::create_dir_all(&serializer_dir)
        .with_context(|| format!("Failed to create directory: {}", serializer_dir.display()))?;

    // Create config file
    let config_path = serializer_dir.join("config.json");
    if !config_path.exists() {
        let config = r#"{
  "version": "1.0.0",
  "formats": {
    "llm": { "extension": ".dxs", "stored": true },
    "human": { "extension": ".dxs.human", "cached": true },
    "machine": { "extension": ".dxs.machine", "cached": true }
  },
  "autoCache": true,
  "cacheOnSave": true
}"#;
        fs::write(&config_path, config)
            .with_context(|| format!("Failed to write config: {}", config_path.display()))?;
        println!("  {} Created {}", style("[OK]").green(), style("config.json").cyan());
    }

    // Create .gitignore for cache files
    let gitignore_path = serializer_dir.join(".gitignore");
    if !gitignore_path.exists() {
        let gitignore = "# DX Serializer cache files\n*.human\n*.machine\n";
        fs::write(&gitignore_path, gitignore)
            .with_context(|| format!("Failed to write .gitignore: {}", gitignore_path.display()))?;
        println!("  {} Created {}", style("[OK]").green(), style(".gitignore").cyan());
    }

    println!();
    println!("{} DX Serializer initialized!", style("[OK]").green());
    println!();
    println!("  Directory structure:");
    println!("    .dx/serializer/");
    println!("      config.json     - Configuration");
    println!("      .gitignore      - Ignore cache files");
    println!("      *.human         - Human format cache");
    println!("      *.machine       - Machine format cache");
    println!();
    println!("  Usage:");
    println!("    Store .dxs files (LLM format) in your project");
    println!("    Editors will show human format automatically");
    println!("    Cache files are generated in .dx/serializer/");

    Ok(())
}

// ============================================================================
// Cache Command
// ============================================================================

async fn generate_cache(input: &PathBuf, force: bool) -> Result<()> {
    let cwd = env::current_dir().context("Failed to get current directory")?;
    let cache_dir = cwd.join(".dx").join("serializer");

    // Ensure cache directory exists
    fs::create_dir_all(&cache_dir)
        .with_context(|| format!("Failed to create cache directory: {}", cache_dir.display()))?;

    if input.is_file() {
        generate_cache_for_file(input, &cache_dir, force).await?;
    } else if input.is_dir() {
        let files = collect_dxs_files(input)?;
        println!("{} Generating cache for {} files...", style("[*]").cyan(), files.len());

        for file in &files {
            if let Err(e) = generate_cache_for_file(file, &cache_dir, force).await {
                println!("  {} {}: {}", style("[ERR]").red(), file.display(), e);
            }
        }
    }

    println!();
    println!("{} Cache generation complete!", style("[OK]").green());

    Ok(())
}

async fn generate_cache_for_file(input: &PathBuf, cache_dir: &PathBuf, force: bool) -> Result<()> {
    let content = fs::read_to_string(input)
        .with_context(|| format!("Failed to read: {}", input.display()))?;

    let filename = input.file_name().and_then(|n| n.to_str()).unwrap_or("unknown");

    // Parse the LLM format
    let doc = llm_to_document(&content)
        .map_err(|e| anyhow::anyhow!("Failed to parse LLM format: {}", e))?;

    // Generate human format cache
    let human_path = cache_dir.join(format!("{}.human", filename));
    if force || !human_path.exists() {
        let human_content = document_to_human(&doc);
        fs::write(&human_path, &human_content)
            .with_context(|| format!("Failed to write: {}", human_path.display()))?;
        println!("  {} {}", style("[OK]").green(), human_path.display());
    }

    // Generate machine format cache
    let machine_path = cache_dir.join(format!("{}.machine", filename));
    if force || !machine_path.exists() {
        let machine_format = document_to_machine(&doc);
        fs::write(&machine_path, &machine_format.data)
            .with_context(|| format!("Failed to write: {}", machine_path.display()))?;
        println!("  {} {}", style("[OK]").green(), machine_path.display());
    }

    Ok(())
}

fn collect_dxs_files(dir: &PathBuf) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    collect_dxs_files_recursive(dir, &mut files)?;
    Ok(files)
}

fn collect_dxs_files_recursive(dir: &PathBuf, files: &mut Vec<PathBuf>) -> Result<()> {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();

            if path.is_dir() {
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if !name.starts_with('.') && name != "node_modules" && name != "target" {
                    collect_dxs_files_recursive(&path, files)?;
                }
            } else if path.is_file() {
                if let Some(ext) = path.extension() {
                    let ext_str = ext.to_str().unwrap_or("");
                    if matches!(ext_str, "dxs" | "dsr" | "dx") {
                        files.push(path);
                    }
                }
            }
        }
    }
    Ok(())
}

// ============================================================================
// Status Command
// ============================================================================

async fn run_status() -> Result<()> {
    let cwd = env::current_dir().context("Failed to get current directory")?;

    println!("{} DX Serializer Status", style("[#]").cyan());
    println!();

    // Check .dx/serializer directory
    let serializer_dir = cwd.join(".dx").join("serializer");

    if serializer_dir.exists() {
        println!("  {} .dx/serializer/ exists", style("[OK]").green());

        // Check config
        let config_path = serializer_dir.join("config.json");
        if config_path.exists() {
            println!("  {} config.json found", style("[OK]").green());
        } else {
            println!("  {} config.json not found", style("[ERR]").red());
        }

        // Count cache files
        let human_count = count_files_with_ext(&serializer_dir, "human");
        let machine_count = count_files_with_ext(&serializer_dir, "machine");

        println!();
        println!("  Cache files:");
        println!("    Human format:   {} files", human_count);
        println!("    Machine format: {} files", machine_count);
    } else {
        println!("  {} .dx/serializer/ not found", style("[ERR]").red());
        println!();
        println!("  Run {} to initialize.", style("dx dxs init").cyan());
    }

    // Count DXS files in project
    let dxs_files = collect_dxs_files(&cwd).unwrap_or_default();
    println!();
    println!("  Project files:");
    println!("    DXS files: {}", dxs_files.len());

    Ok(())
}

fn count_files_with_ext(dir: &PathBuf, ext: &str) -> usize {
    fs::read_dir(dir)
        .map(|entries| {
            entries
                .flatten()
                .filter(|e| {
                    e.path().extension().and_then(|e| e.to_str()).map(|e| e == ext).unwrap_or(false)
                })
                .count()
        })
        .unwrap_or(0)
}
