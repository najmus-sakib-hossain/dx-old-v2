//! Check Commands
//!
//! Commands for linting and code quality checking.

use anyhow::{Context, Result};
use clap::{Subcommand, ValueEnum};
use console::style;
use std::path::PathBuf;
use std::time::Instant;

use dx_check::{Checker, CheckerConfig, DiagnosticSeverity, FixEngine};

/// Output format for check results (specialized for linting output)
#[derive(Clone, Copy, Debug, ValueEnum, Default)]
pub enum CheckOutputFormat {
    /// Colored terminal output with context
    #[default]
    Pretty,
    /// One line per diagnostic
    Compact,
    /// Machine-readable JSON
    Json,
    /// GitHub Actions annotations
    Github,
    /// JUnit XML format
    Junit,
}

/// Check commands for linting
#[derive(Subcommand, Debug)]
#[command(after_help = r#"EXAMPLES:
    # Lint current directory
    dx check lint

    # Lint specific files
    dx check lint src/main.rs src/lib.rs

    # Auto-fix issues
    dx check lint --fix

    # Output as JSON
    dx check lint --format json

    # Limit errors shown
    dx check lint --max-errors 50

    # List available rules
    dx check rule list

    # Show rule details
    dx check rule show no-console

    # Analyze project structure
    dx check analyze
"#)]
pub enum CheckCommands {
    /// Lint files for issues (default command)
    Lint {
        /// Files or directories to check
        #[arg(default_value = ".")]
        paths: Vec<PathBuf>,

        /// Apply auto-fixes for fixable rules
        #[arg(short, long)]
        fix: bool,

        /// Output format
        #[arg(short = 'F', long, default_value = "pretty")]
        format: CheckOutputFormat,

        /// Show timing and processing information
        #[arg(short, long)]
        verbose: bool,

        /// Maximum number of errors to report (0 = unlimited)
        #[arg(long, default_value = "100")]
        max_errors: usize,
    },

    /// Rule management
    #[command(subcommand)]
    Rule(RuleCommands),

    /// Analyze project structure and conventions
    Analyze {
        /// Project directory to analyze
        #[arg(default_value = ".")]
        path: PathBuf,
    },

    /// Cache management
    #[command(subcommand)]
    Cache(CheckCacheCommands),
}

/// Rule management subcommands
#[derive(Subcommand, Debug)]
pub enum RuleCommands {
    /// List all available rules
    List {
        /// Filter by category
        #[arg(short, long)]
        category: Option<String>,

        /// Show only enabled rules
        #[arg(short, long)]
        enabled: bool,
    },

    /// Show details for a specific rule
    Show {
        /// Rule ID (e.g., "no-console")
        rule_id: String,
    },
}

/// Cache management subcommands
#[derive(Subcommand, Debug)]
pub enum CheckCacheCommands {
    /// Clear the AST cache
    Clear,

    /// Show cache statistics
    Stats,
}

impl CheckCommands {
    pub async fn execute(self) -> Result<()> {
        match self {
            CheckCommands::Lint {
                paths,
                fix,
                format,
                verbose,
                max_errors,
            } => lint_files(paths, fix, format, verbose, max_errors).await,
            CheckCommands::Rule(cmd) => cmd.execute().await,
            CheckCommands::Analyze { path } => analyze_project(path).await,
            CheckCommands::Cache(cmd) => cmd.execute().await,
        }
    }
}

impl RuleCommands {
    pub async fn execute(self) -> Result<()> {
        match self {
            RuleCommands::List { category, enabled } => list_rules(category, enabled).await,
            RuleCommands::Show { rule_id } => show_rule(rule_id).await,
        }
    }
}

impl CheckCacheCommands {
    pub async fn execute(self) -> Result<()> {
        match self {
            CheckCacheCommands::Clear => clear_cache().await,
            CheckCacheCommands::Stats => show_cache_stats().await,
        }
    }
}

async fn lint_files(
    paths: Vec<PathBuf>,
    fix: bool,
    format: CheckOutputFormat,
    verbose: bool,
    max_errors: usize,
) -> Result<()> {
    let start = Instant::now();

    if verbose {
        println!("{} Starting lint check...", style("🔍").cyan());
    }

    // Create checker with auto-detection
    let project_root = std::env::current_dir()?;
    let checker = Checker::with_auto_detect(&project_root);

    // Check all paths
    let mut all_diagnostics = Vec::new();
    let mut total_files = 0;

    for path in &paths {
        let result = checker.check_path(path)?;
        total_files += result.files_checked;
        all_diagnostics.extend(result.diagnostics);
    }

    // Apply fixes if requested
    if fix {
        let fix_engine = FixEngine::new();
        let fixable_count = all_diagnostics.iter().filter(|d| d.fix.is_some()).count();

        if fixable_count > 0 {
            println!("{} Applying {} fixes...", style("🔧").cyan(), fixable_count);

            // Group diagnostics by file
            let mut by_file: std::collections::HashMap<PathBuf, Vec<_>> =
                std::collections::HashMap::new();
            for diag in &all_diagnostics {
                if diag.fix.is_some() {
                    by_file.entry(diag.file.clone()).or_default().push(diag.clone());
                }
            }

            // Apply fixes to each file
            for (file_path, file_diagnostics) in by_file {
                if let Ok(source) = std::fs::read(&file_path) {
                    let fixed = fix_engine.apply_all_fixes(&source, &file_diagnostics);
                    if let Err(e) = std::fs::write(&file_path, &fixed) {
                        eprintln!(
                            "{} Failed to write {}: {}",
                            style("✗").red(),
                            file_path.display(),
                            e
                        );
                    }
                }
            }

            // Re-check to get remaining diagnostics
            all_diagnostics.clear();
            for path in &paths {
                let result = checker.check_path(path)?;
                all_diagnostics.extend(result.diagnostics);
            }
        }
    }

    // Limit errors if requested
    let limited = if max_errors > 0 && all_diagnostics.len() > max_errors {
        let truncated = all_diagnostics.len() - max_errors;
        all_diagnostics.truncate(max_errors);
        Some(truncated)
    } else {
        None
    };

    // Output results
    match format {
        CheckOutputFormat::Pretty => output_pretty(&all_diagnostics, verbose),
        CheckOutputFormat::Compact => output_compact(&all_diagnostics),
        CheckOutputFormat::Json => output_json(&all_diagnostics)?,
        CheckOutputFormat::Github => output_github(&all_diagnostics),
        CheckOutputFormat::Junit => output_junit(&all_diagnostics)?,
    }

    let duration = start.elapsed();
    let error_count = all_diagnostics
        .iter()
        .filter(|d| d.severity == DiagnosticSeverity::Error)
        .count();
    let warning_count = all_diagnostics
        .iter()
        .filter(|d| d.severity == DiagnosticSeverity::Warning)
        .count();

    // Summary
    println!();
    if error_count > 0 || warning_count > 0 {
        println!(
            "{} Found {} errors and {} warnings in {} files",
            style("⚠").yellow(),
            style(error_count).red().bold(),
            style(warning_count).yellow(),
            total_files
        );
    } else {
        println!("{} No issues found in {} files", style("✓").green(), total_files);
    }

    if let Some(truncated) = limited {
        println!(
            "  {} {} more issues not shown (use --max-errors 0 to show all)",
            style("...").dim(),
            truncated
        );
    }

    if verbose {
        println!(
            "  Completed in {:.2}ms ({:.0} files/sec)",
            duration.as_secs_f64() * 1000.0,
            total_files as f64 / duration.as_secs_f64()
        );
    }

    // Return error if there were lint errors
    if error_count > 0 {
        return Err(anyhow::anyhow!("Lint check failed with {} error(s)", error_count));
    }

    Ok(())
}

fn output_pretty(diagnostics: &[dx_check::Diagnostic], _verbose: bool) {
    for diag in diagnostics {
        let severity_style = match diag.severity {
            DiagnosticSeverity::Error => style("error").red().bold(),
            DiagnosticSeverity::Warning => style("warning").yellow().bold(),
            DiagnosticSeverity::Info => style("info").blue(),
            DiagnosticSeverity::Hint => style("hint").dim(),
        };

        println!("{}[{}]: {}", severity_style, style(&diag.rule_id).cyan(), diag.message);
        println!(
            "  {} {}:{}:{}",
            style("-->").blue(),
            diag.file.display(),
            diag.span.start,
            diag.span.end
        );

        if let Some(suggestion) = &diag.suggestion {
            println!("  {} {}", style("help:").green(), suggestion);
        }

        if diag.fix.is_some() {
            println!("  {} run with --fix to apply", style("fix:").cyan());
        }

        println!();
    }
}

fn output_compact(diagnostics: &[dx_check::Diagnostic]) {
    for diag in diagnostics {
        let severity = match diag.severity {
            DiagnosticSeverity::Error => "E",
            DiagnosticSeverity::Warning => "W",
            DiagnosticSeverity::Info => "I",
            DiagnosticSeverity::Hint => "H",
        };

        println!(
            "{}:{}:{}: {} [{}] {}",
            diag.file.display(),
            diag.span.start,
            diag.span.end,
            severity,
            diag.rule_id,
            diag.message
        );
    }
}

fn output_json(diagnostics: &[dx_check::Diagnostic]) -> Result<()> {
    #[derive(serde::Serialize)]
    struct JsonDiagnostic {
        file: String,
        start: u32,
        end: u32,
        severity: String,
        rule_id: String,
        message: String,
        suggestion: Option<String>,
        fixable: bool,
    }

    let json_diagnostics: Vec<JsonDiagnostic> = diagnostics
        .iter()
        .map(|d| JsonDiagnostic {
            file: d.file.display().to_string(),
            start: d.span.start,
            end: d.span.end,
            severity: format!("{:?}", d.severity).to_lowercase(),
            rule_id: d.rule_id.clone(),
            message: d.message.clone(),
            suggestion: d.suggestion.clone(),
            fixable: d.fix.is_some(),
        })
        .collect();

    println!("{}", serde_json::to_string_pretty(&json_diagnostics)?);
    Ok(())
}

fn output_github(diagnostics: &[dx_check::Diagnostic]) {
    for diag in diagnostics {
        let level = match diag.severity {
            DiagnosticSeverity::Error => "error",
            DiagnosticSeverity::Warning => "warning",
            DiagnosticSeverity::Info | DiagnosticSeverity::Hint => "notice",
        };

        println!(
            "::{} file={},line={},col={}::{}",
            level,
            diag.file.display(),
            diag.span.start,
            0,
            diag.message.replace('\n', "%0A")
        );
    }
}

fn output_junit(diagnostics: &[dx_check::Diagnostic]) -> Result<()> {
    let error_count =
        diagnostics.iter().filter(|d| d.severity == DiagnosticSeverity::Error).count();

    println!(r#"<?xml version="1.0" encoding="UTF-8"?>"#);
    println!(
        r#"<testsuite name="dx-check" tests="{}" failures="{}">"#,
        diagnostics.len(),
        error_count
    );

    for diag in diagnostics {
        let test_name = format!("{}:{}", diag.file.display(), diag.rule_id);
        println!(r#"  <testcase name="{}">"#, test_name);

        if diag.severity == DiagnosticSeverity::Error {
            println!(
                r#"    <failure message="{}">{}</failure>"#,
                diag.message.replace('"', "&quot;"),
                diag.message
            );
        }

        println!("  </testcase>");
    }

    println!("</testsuite>");
    Ok(())
}

async fn list_rules(category: Option<String>, enabled_only: bool) -> Result<()> {
    let config = CheckerConfig::default();
    let checker = Checker::new(config);
    let registry = checker.registry();

    println!("{} Available Rules", style("📋").cyan());
    println!();

    let rules = registry.enabled_rules();
    let mut count = 0;

    for (rule, severity) in rules {
        let meta = rule.meta();

        // Filter by category if specified
        if let Some(ref cat) = category {
            let rule_cat = meta.category.as_str().to_lowercase();
            if !rule_cat.contains(&cat.to_lowercase()) {
                continue;
            }
        }

        // Filter by enabled if specified
        if enabled_only && severity == dx_check::rules::Severity::Off {
            continue;
        }

        let severity_str = match severity {
            dx_check::rules::Severity::Off => style("off").dim(),
            dx_check::rules::Severity::Warn => style("warn").yellow(),
            dx_check::rules::Severity::Error => style("error").red(),
        };

        let fixable = if meta.fixable {
            style("🔧").green()
        } else {
            style("  ").dim()
        };

        println!(
            "  {} {} {} {}",
            fixable,
            style(meta.name).cyan(),
            severity_str,
            style(meta.description).dim()
        );

        count += 1;
    }

    println!();
    println!("  Total: {} rules", count);

    Ok(())
}

async fn show_rule(rule_id: String) -> Result<()> {
    let config = CheckerConfig::default();
    let checker = Checker::new(config);
    let registry = checker.registry();

    if let Some(rule) = registry.get(&rule_id) {
        let meta = rule.meta();
        println!("{} Rule: {}", style("📖").cyan(), style(meta.name).bold());
        println!();
        println!("  Category:    {}", meta.category.as_str());
        println!("  Severity:    {:?}", meta.default_severity);
        println!("  Fixable:     {}", if meta.fixable { "Yes" } else { "No" });
        println!();
        println!("  Description:");
        println!("    {}", meta.description);
        println!();
        println!("  Documentation:");
        if let Some(docs_url) = meta.docs_url {
            println!("    {}", docs_url);
        } else {
            println!("    No documentation URL available");
        }
    } else {
        println!("{} Rule not found: {}", style("✗").red(), rule_id);
        println!("  Use {} to see available rules", style("dx check rule list").cyan());
    }

    Ok(())
}

async fn analyze_project(path: PathBuf) -> Result<()> {
    println!("{} Analyzing project...", style("🔍").cyan());
    println!();

    let profile = dx_check::ProjectProfile::detect(&path);

    println!("  {}", style("Project Analysis").bold());
    println!();

    // Display frameworks
    if profile.frameworks.is_empty() {
        println!("  Frameworks:   None detected");
    } else {
        let framework_names: Vec<_> = profile.frameworks.iter().map(|f| f.as_str()).collect();
        println!("  Frameworks:   {}", framework_names.join(", "));
    }

    // Display language
    println!(
        "  Language:     {}",
        match profile.language {
            dx_check::project::Language::JavaScript => "JavaScript",
            dx_check::project::Language::TypeScript => "TypeScript",
        }
    );

    // Display test framework
    if let Some(ref test_framework) = profile.test_framework {
        println!(
            "  Test Runner:  {}",
            match test_framework {
                dx_check::project::TestFramework::Jest => "Jest",
                dx_check::project::TestFramework::Vitest => "Vitest",
                dx_check::project::TestFramework::Mocha => "Mocha",
                dx_check::project::TestFramework::Ava => "AVA",
                dx_check::project::TestFramework::Playwright => "Playwright",
                dx_check::project::TestFramework::Cypress => "Cypress",
            }
        );
    } else {
        println!("  Test Runner:  None detected");
    }

    // Display package manager
    println!(
        "  Package Mgr:  {}",
        match profile.package_manager {
            dx_check::project::PackageManager::Npm => "npm",
            dx_check::project::PackageManager::Yarn => "yarn",
            dx_check::project::PackageManager::Pnpm => "pnpm",
            dx_check::project::PackageManager::Bun => "bun",
        }
    );

    // Display monorepo info
    if let Some(ref mono) = profile.monorepo {
        println!(
            "  Monorepo:     {} ({} packages)",
            match mono.kind {
                dx_check::project::MonorepoKind::PnpmWorkspace => "pnpm workspace",
                dx_check::project::MonorepoKind::YarnWorkspace => "yarn workspace",
                dx_check::project::MonorepoKind::NpmWorkspace => "npm workspace",
                dx_check::project::MonorepoKind::Turborepo => "Turborepo",
                dx_check::project::MonorepoKind::Nx => "Nx",
                dx_check::project::MonorepoKind::Lerna => "Lerna",
            },
            mono.packages.len()
        );
    }

    println!();

    // Display style conventions
    println!("  {}", style("Style Conventions").bold());
    println!(
        "    Semicolons:      {}",
        if profile.style.semicolons {
            "Yes"
        } else {
            "No"
        }
    );
    println!(
        "    Quotes:          {}",
        match profile.style.quotes {
            dx_check::project::QuoteStyle::Single => "Single",
            dx_check::project::QuoteStyle::Double => "Double",
        }
    );
    println!(
        "    Indentation:     {}",
        match profile.style.indent {
            dx_check::project::IndentStyle::Tabs => "Tabs".to_string(),
            dx_check::project::IndentStyle::Spaces(n) => format!("{} spaces", n),
        }
    );
    println!(
        "    Trailing Commas: {}",
        match profile.style.trailing_commas {
            dx_check::project::TrailingCommas::None => "None",
            dx_check::project::TrailingCommas::Es5 => "ES5",
            dx_check::project::TrailingCommas::All => "All",
        }
    );

    Ok(())
}

async fn clear_cache() -> Result<()> {
    println!("{} Clearing AST cache...", style("🗑").cyan());

    // Clear the cache directory
    let cache_dir = std::env::current_dir()?.join(".dx").join("check-cache");
    if cache_dir.exists() {
        std::fs::remove_dir_all(&cache_dir).with_context(|| {
            format!("Failed to remove cache directory: {}", cache_dir.display())
        })?;
        println!("{} Cache cleared", style("✓").green());
    } else {
        println!("{} No cache to clear", style("ℹ").blue());
    }

    Ok(())
}

async fn show_cache_stats() -> Result<()> {
    println!("{} AST Cache Statistics", style("📊").cyan());
    println!();

    let cache_dir = std::env::current_dir()?.join(".dx").join("check-cache");
    if cache_dir.exists() {
        let mut total_size = 0u64;
        let mut file_count = 0usize;

        for entry in walkdir::WalkDir::new(&cache_dir).into_iter().flatten() {
            if entry.file_type().is_file() {
                if let Ok(meta) = entry.metadata() {
                    total_size += meta.len();
                    file_count += 1;
                }
            }
        }

        println!("  Location:  {}", cache_dir.display());
        println!("  Files:     {}", file_count);
        println!("  Size:      {} KB", total_size / 1024);
    } else {
        println!("  {}", style("No cache directory found").dim());
    }

    Ok(())
}
