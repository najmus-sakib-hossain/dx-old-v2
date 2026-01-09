//! Generator CLI Commands
//!
//! Commands for generating files from templates using dx-generator.
//!
//! ## Features
//!
//! - `dx gen run` - Generate from a template
//! - `dx gen list` - List available templates
//! - `dx gen init` - Initialize template directory
//! - `dx gen compile` - Compile templates to binary format
//! - `dx gen scaffold` - Generate multi-file project structures
//! - `dx gen watch` - Watch for file changes and regenerate
//! - `dx gen stats` - Show generation statistics
//! - `dx gen registry` - Registry operations (search, install, publish)

use anyhow::{Context, Result};
use clap::Subcommand;
use console::style;
use serde::Serialize;
use std::path::PathBuf;

use crate::output::OutputFormat;

/// Generator subcommands
#[derive(Subcommand, Debug)]
#[command(after_help = r#"EXAMPLES:
    # Generate from template
    dx gen run component --param name=Button

    # Generate with output path
    dx gen run component --param name=Button --output src/components/button.rs

    # Preview without writing (dry run)
    dx gen run component --param name=Button --dry-run

    # List available templates
    dx gen list

    # Filter by category
    dx gen list --category rust

    # Initialize template directory
    dx gen init --examples

    # Compile a template
    dx gen compile template.hbs

    # Scaffold a project
    dx gen scaffold rust-crate --param name=my_lib

    # Show generation statistics
    dx gen stats

    # Output as JSON
    dx gen list --format json
"#)]
pub enum GenCommands {
    /// Generate from a template
    Run {
        /// Template name or path
        template: String,

        /// Output path (optional, uses template default)
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Parameters as key=value pairs
        #[arg(short, long, value_parser = parse_param)]
        param: Vec<(String, String)>,

        /// Dry run - preview without writing
        #[arg(long)]
        dry_run: bool,

        /// Force overwrite existing files
        #[arg(short, long)]
        force: bool,

        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },

    /// List available templates
    List {
        /// Filter by category/tag
        #[arg(short, long)]
        category: Option<String>,

        /// Output format
        #[arg(short, long, default_value = "table")]
        format: OutputFormat,
    },

    /// Initialize template directory with examples
    Init {
        /// Include example templates
        #[arg(long)]
        examples: bool,

        /// Target directory (default: .dx/templates)
        #[arg(short, long)]
        target: Option<PathBuf>,
    },

    /// Compile a template to binary format
    Compile {
        /// Source template file (.hbs, .dxt.hbs)
        source: PathBuf,

        /// Output binary file (.dxt)
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Validate only, don't write
        #[arg(long)]
        check: bool,

        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },

    /// Scaffold a multi-file project
    Scaffold {
        /// Bundle name
        bundle: String,

        /// Target directory
        #[arg(short, long, default_value = ".")]
        target: PathBuf,

        /// Parameters as key=value pairs
        #[arg(short, long, value_parser = parse_param)]
        param: Vec<(String, String)>,

        /// Dry run - preview without writing
        #[arg(long)]
        dry_run: bool,

        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },

    /// Watch for file changes and regenerate
    Watch {
        /// Config file (default: dx.toml)
        #[arg(short, long)]
        config: Option<PathBuf>,

        /// Debounce time in milliseconds
        #[arg(long, default_value = "500")]
        debounce: u64,
    },

    /// Show generation statistics
    Stats {
        /// Reset statistics
        #[arg(long)]
        reset: bool,

        /// Output format
        #[arg(short, long, default_value = "table")]
        format: OutputFormat,
    },

    /// Registry operations
    #[command(subcommand)]
    Registry(RegistryCommands),
}

/// Registry subcommands
#[derive(Subcommand, Debug)]
pub enum RegistryCommands {
    /// Search for templates
    Search {
        /// Search query
        query: String,

        /// Maximum results
        #[arg(short, long, default_value = "20")]
        limit: usize,

        /// Output format
        #[arg(short, long, default_value = "table")]
        format: OutputFormat,
    },

    /// Install a template from registry
    Install {
        /// Template ID
        template: String,

        /// Target directory
        #[arg(short, long)]
        target: Option<PathBuf>,
    },

    /// Publish a template to registry
    Publish {
        /// Template path
        #[arg(default_value = ".")]
        path: PathBuf,

        /// Skip validation
        #[arg(long)]
        skip_validation: bool,
    },
}

/// Parse a key=value parameter
fn parse_param(s: &str) -> Result<(String, String), String> {
    let pos = s
        .find('=')
        .ok_or_else(|| format!("invalid parameter: no '=' found in '{}'", s))?;
    Ok((s[..pos].to_string(), s[pos + 1..].to_string()))
}

// ============================================================================
// JSON Response Structures
// ============================================================================

#[derive(Serialize)]
struct GenerateResult {
    success: bool,
    template: String,
    output_path: Option<String>,
    bytes: usize,
    time_ms: f64,
    tokens_saved: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

#[derive(Serialize)]
struct TemplateListResult {
    success: bool,
    total: usize,
    templates: Vec<TemplateInfo>,
}

#[derive(Serialize)]
struct TemplateInfo {
    id: String,
    name: String,
    description: String,
    version: String,
    tags: Vec<String>,
    parameters: Vec<ParameterInfo>,
}

#[derive(Serialize)]
struct ParameterInfo {
    name: String,
    #[serde(rename = "type")]
    value_type: String,
    required: bool,
    default: Option<String>,
}

#[derive(Serialize)]
struct CompileResult {
    success: bool,
    source: String,
    output: Option<String>,
    placeholders: usize,
    strings: usize,
    output_size: usize,
    compile_time_ms: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

#[derive(Serialize)]
struct ScaffoldResult {
    success: bool,
    bundle: String,
    files_created: Vec<String>,
    total_bytes: usize,
    time_ms: f64,
}

#[derive(Serialize)]
struct StatsResult {
    success: bool,
    total_generations: u64,
    total_bytes: u64,
    total_time_ms: f64,
    cache_hit_rate: f64,
    bytes_saved_patching: u64,
    estimated_tokens_saved: u64,
    per_template: Vec<TemplateStatsInfo>,
}

#[derive(Serialize)]
struct TemplateStatsInfo {
    id: String,
    uses: u64,
    total_bytes: u64,
    avg_time_ms: f64,
}

#[derive(Serialize)]
struct RegistrySearchResult {
    success: bool,
    total: usize,
    results: Vec<TemplateInfo>,
}

// ============================================================================
// Command Execution
// ============================================================================

impl GenCommands {
    pub async fn execute(self) -> Result<()> {
        match self {
            GenCommands::Run {
                template,
                output,
                param,
                dry_run,
                force,
                format,
            } => run_generate(&template, output, param, dry_run, force, &format).await,

            GenCommands::List { category, format } => {
                list_templates(category.as_deref(), &format).await
            }

            GenCommands::Init { examples, target } => init_templates(examples, target).await,

            GenCommands::Compile {
                source,
                output,
                check,
                format,
            } => compile_template(&source, output, check, &format).await,

            GenCommands::Scaffold {
                bundle,
                target,
                param,
                dry_run,
                format,
            } => run_scaffold(&bundle, &target, param, dry_run, &format).await,

            GenCommands::Watch { config, debounce } => run_watch(config, debounce).await,

            GenCommands::Stats { reset, format } => show_stats(reset, &format).await,

            GenCommands::Registry(cmd) => cmd.execute().await,
        }
    }
}

impl RegistryCommands {
    pub async fn execute(self) -> Result<()> {
        match self {
            RegistryCommands::Search {
                query,
                limit,
                format,
            } => registry_search(&query, limit, &format).await,
            RegistryCommands::Install { template, target } => {
                registry_install(&template, target).await
            }
            RegistryCommands::Publish {
                path,
                skip_validation,
            } => registry_publish(&path, skip_validation).await,
        }
    }
}

// ============================================================================
// Run Generate Command
// ============================================================================

async fn run_generate(
    template_name: &str,
    output: Option<PathBuf>,
    params: Vec<(String, String)>,
    dry_run: bool,
    force: bool,
    format: &OutputFormat,
) -> Result<()> {
    use dx_generator::{Parameters, Renderer, Template, TemplateRegistry};

    let start = std::time::Instant::now();

    // Initialize registry and find template
    let mut registry = TemplateRegistry::new(".dx/templates")
        .with_search_path(dirs::home_dir().unwrap_or_default().join(".dx/templates"));

    registry.scan().context("Failed to scan template registry")?;

    let template_meta = registry.get(template_name).ok_or_else(|| {
        anyhow::anyhow!(
            "Template '{}' not found. Run 'dx gen list' to see available templates.",
            template_name
        )
    })?;

    // Build parameters
    let mut gen_params = Parameters::new();
    for (key, value) in &params {
        gen_params = gen_params.set(key.as_str(), value.as_str());
    }

    // Load template
    let template = Template::load(&template_meta.path).context("Failed to load template")?;

    let template_size =
        std::fs::metadata(&template_meta.path).map(|m| m.len() as usize).unwrap_or(0);

    // Render template
    let mut renderer = Renderer::new();
    let render_output = renderer
        .render(template.inner(), &gen_params)
        .context("Failed to render template")?;

    let output_content = render_output.as_str().unwrap_or("").to_string();

    let elapsed = start.elapsed();
    let bytes = output_content.len();
    let tokens_saved = dx_generator::GenerationMetrics::estimate_tokens_saved(bytes, template_size);

    // Determine output path
    let output_path = output.unwrap_or_else(|| {
        let pattern = &template_meta.output_pattern;
        if pattern.is_empty() {
            PathBuf::from(format!("{}.out", template_name))
        } else {
            // Simple placeholder replacement
            let mut path = pattern.clone();
            for (key, value) in &params {
                path = path.replace(&format!("{{{{{}}}}}", key), value);
            }
            PathBuf::from(path)
        }
    });

    // Check if output exists
    if output_path.exists() && !force && !dry_run {
        return Err(anyhow::anyhow!(
            "Output file '{}' already exists. Use --force to overwrite.",
            output_path.display()
        ));
    }

    // Write output (unless dry run)
    if !dry_run {
        if let Some(parent) = output_path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create directory: {}", parent.display()))?;
        }
        std::fs::write(&output_path, &output_content)
            .with_context(|| format!("Failed to write output file: {}", output_path.display()))?;
    }

    // Output result
    match format {
        OutputFormat::Json => {
            let result = GenerateResult {
                success: true,
                template: template_name.to_string(),
                output_path: if dry_run {
                    None
                } else {
                    Some(output_path.display().to_string())
                },
                bytes,
                time_ms: elapsed.as_secs_f64() * 1000.0,
                tokens_saved,
                error: None,
            };
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        OutputFormat::Table => {
            println!();
            if dry_run {
                println!("{} Dry run - preview of generation:", style("👁").cyan());
            } else {
                println!("{} Generated successfully!", style("✓").green());
            }
            println!();
            let output_display = output_path.display().to_string();
            println!("  Template:     {}", template_name);
            println!(
                "  Output:       {}",
                if dry_run {
                    "(not written)"
                } else {
                    &output_display
                }
            );
            println!("  Size:         {} bytes", bytes);
            println!("  Time:         {:.2}ms", elapsed.as_secs_f64() * 1000.0);
            println!("  Tokens saved: ~{}", tokens_saved);

            if dry_run {
                println!();
                println!("{}", style("Preview:").bold());
                println!("{}", "-".repeat(60));
                let preview = if output_content.len() > 500 {
                    format!("{}...\n(truncated)", &output_content[..500])
                } else {
                    output_content.clone()
                };
                println!("{}", preview);
            }
        }
        OutputFormat::Simple => {
            if dry_run {
                println!("{}", output_content);
            } else {
                println!("{}", output_path.display());
            }
        }
    }

    Ok(())
}

// ============================================================================
// List Templates Command
// ============================================================================

async fn list_templates(category: Option<&str>, format: &OutputFormat) -> Result<()> {
    use dx_generator::TemplateRegistry;

    let mut registry = TemplateRegistry::new(".dx/templates")
        .with_search_path(dirs::home_dir().unwrap_or_default().join(".dx/templates"));

    let count = registry.scan().context("Failed to scan template registry")?;

    let templates = if let Some(cat) = category {
        registry.filter_by_tag(cat)
    } else {
        registry.list()
    };

    match format {
        OutputFormat::Json => {
            let template_infos: Vec<TemplateInfo> = templates
                .iter()
                .map(|t| TemplateInfo {
                    id: t.id.clone(),
                    name: t.name.clone(),
                    description: t.description.clone(),
                    version: t.version.clone(),
                    tags: t.tags.clone(),
                    parameters: t
                        .parameters
                        .iter()
                        .map(|p| ParameterInfo {
                            name: p.name.clone(),
                            value_type: p.value_type.clone(),
                            required: p.required,
                            default: p.default.clone(),
                        })
                        .collect(),
                })
                .collect();

            let result = TemplateListResult {
                success: true,
                total: template_infos.len(),
                templates: template_infos,
            };
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        OutputFormat::Table => {
            println!();
            println!(
                "{} Found {} templates (scanned {} files)",
                style("📦").cyan(),
                templates.len(),
                count
            );
            println!();

            if templates.is_empty() {
                println!(
                    "  No templates found. Run 'dx gen init --examples' to create example templates."
                );
            } else {
                println!(
                    "{:<20} {:<30} {:<15} {}",
                    style("ID").bold(),
                    style("NAME").bold(),
                    style("VERSION").bold(),
                    style("TAGS").bold()
                );
                println!("{}", "─".repeat(80));

                for t in &templates {
                    let tags = if t.tags.is_empty() {
                        "-".to_string()
                    } else {
                        t.tags.join(", ")
                    };
                    println!(
                        "{:<20} {:<30} {:<15} {}",
                        truncate(&t.id, 18),
                        truncate(&t.name, 28),
                        &t.version,
                        truncate(&tags, 20)
                    );
                }
            }
        }
        OutputFormat::Simple => {
            for t in &templates {
                println!("{}\t{}\t{}", t.id, t.name, t.version);
            }
        }
    }

    Ok(())
}

// ============================================================================
// Init Templates Command
// ============================================================================

async fn init_templates(examples: bool, target: Option<PathBuf>) -> Result<()> {
    let target_dir = target.unwrap_or_else(|| PathBuf::from(".dx/templates"));

    // Create directory
    std::fs::create_dir_all(&target_dir).context("Failed to create template directory")?;

    println!("{} Initializing template directory...", style("⚙").cyan());

    if examples {
        // Create example templates
        create_example_templates(&target_dir)?;
        println!("{} Created example templates in {}", style("✓").green(), target_dir.display());
    } else {
        println!("{} Created template directory: {}", style("✓").green(), target_dir.display());
    }

    println!();
    println!("  Next steps:");
    println!("    1. Add .hbs template files to {}", target_dir.display());
    println!("    2. Run 'dx gen compile <template.hbs>' to compile");
    println!("    3. Run 'dx gen list' to see available templates");

    Ok(())
}

fn create_example_templates(target_dir: &PathBuf) -> Result<()> {
    // Component template
    let component_template = r#"// {{ name }} Component
// Generated by dx-generator

pub struct {{ name }} {
    // Add fields here
}

impl {{ name }} {
    pub fn new() -> Self {
        Self {
            // Initialize fields
        }
    }
}

impl Default for {{ name }} {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_{{ name | snake_case }}_new() {
        let instance = {{ name }}::new();
        // Add assertions
    }
}
"#;

    // Model template
    let model_template = r#"// {{ name }} Model
// Generated by dx-generator

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct {{ name }} {
    pub id: String,
    // Add fields here
}

impl {{ name }} {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
        }
    }
}
"#;

    // Test template
    let test_template = r#"// Tests for {{ name }}
// Generated by dx-generator

use super::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_{{ name | snake_case }}_creation() {
        // Test creation
    }

    #[test]
    fn test_{{ name | snake_case }}_default() {
        let instance = {{ name }}::default();
        // Add assertions
    }
}
"#;

    std::fs::write(target_dir.join("component.hbs"), component_template)?;
    std::fs::write(target_dir.join("model.hbs"), model_template)?;
    std::fs::write(target_dir.join("test.hbs"), test_template)?;

    Ok(())
}

// ============================================================================
// Compile Template Command
// ============================================================================

async fn compile_template(
    source: &PathBuf,
    output: Option<PathBuf>,
    check: bool,
    format: &OutputFormat,
) -> Result<()> {
    use dx_generator::{CompileOptions, Compiler};

    let start = std::time::Instant::now();

    // Validate source exists
    if !source.exists() {
        return Err(anyhow::anyhow!("Source file not found: {}", source.display()));
    }

    let compiler = Compiler::new();

    // Compile template
    let (template, stats) = compiler
        .compile_with_stats(
            &std::fs::read(source)
                .with_context(|| format!("Failed to read source file: {}", source.display()))?,
            CompileOptions::with_name(
                source.file_stem().and_then(|s| s.to_str()).unwrap_or("template"),
            ),
        )
        .context("Compilation failed")?;

    let elapsed = start.elapsed();

    // Determine output path
    let output_path = output.unwrap_or_else(|| {
        let mut path = source.clone();
        path.set_extension("dxt");
        path
    });

    // Write output (unless check mode)
    if !check {
        let bytes = template.to_bytes();
        std::fs::write(&output_path, &bytes).with_context(|| {
            format!("Failed to write compiled template: {}", output_path.display())
        })?;
    }

    match format {
        OutputFormat::Json => {
            let result = CompileResult {
                success: true,
                source: source.display().to_string(),
                output: if check {
                    None
                } else {
                    Some(output_path.display().to_string())
                },
                placeholders: stats.placeholders,
                strings: stats.unique_strings,
                output_size: stats.output_size,
                compile_time_ms: elapsed.as_secs_f64() * 1000.0,
                error: None,
            };
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        OutputFormat::Table => {
            println!();
            if check {
                println!("{} Template validation passed!", style("✓").green());
            } else {
                println!("{} Template compiled successfully!", style("✓").green());
            }
            println!();
            println!("  Source:       {}", source.display());
            if !check {
                println!("  Output:       {}", output_path.display());
            }
            println!("  Placeholders: {}", stats.placeholders);
            println!("  Strings:      {}", stats.unique_strings);
            println!("  Output size:  {} bytes", stats.output_size);
            println!("  Compile time: {:.2}ms", elapsed.as_secs_f64() * 1000.0);
        }
        OutputFormat::Simple => {
            if check {
                println!("ok");
            } else {
                println!("{}", output_path.display());
            }
        }
    }

    Ok(())
}

// ============================================================================
// Scaffold Command
// ============================================================================

async fn run_scaffold(
    bundle_name: &str,
    target: &PathBuf,
    params: Vec<(String, String)>,
    dry_run: bool,
    format: &OutputFormat,
) -> Result<()> {
    use dx_generator::{FusionBundle, Parameters};

    let start = std::time::Instant::now();

    // Build parameters
    let mut gen_params = Parameters::new();
    for (key, value) in &params {
        gen_params = gen_params.set(key.as_str(), value.as_str());
    }

    // Look for bundle definition
    let bundle_path = PathBuf::from(".dx/bundles").join(format!("{}.toml", bundle_name));

    let bundle = if bundle_path.exists() {
        // Load bundle from file (future: parse TOML)
        FusionBundle::new(bundle_name)
            .with_description(format!("Bundle loaded from {}", bundle_path.display()))
    } else {
        // Check for built-in bundles
        match bundle_name {
            "rust-crate" => create_rust_crate_bundle(),
            "react-component" => create_react_component_bundle(),
            _ => {
                return Err(anyhow::anyhow!(
                    "Bundle '{}' not found. Available bundles: rust-crate, react-component",
                    bundle_name
                ));
            }
        }
    };

    // Generate outputs
    let outputs = bundle.generate(&gen_params)?;

    let elapsed = start.elapsed();
    let total_bytes: usize = outputs.iter().map(|o| o.content.len()).sum();
    let files: Vec<String> =
        outputs.iter().map(|o| target.join(&o.path).display().to_string()).collect();

    // Write files (unless dry run)
    if !dry_run {
        for output in &outputs {
            let full_path = target.join(&output.path);
            if let Some(parent) = full_path.parent() {
                std::fs::create_dir_all(parent)
                    .with_context(|| format!("Failed to create directory: {}", parent.display()))?;
            }
            std::fs::write(&full_path, &output.content)
                .with_context(|| format!("Failed to write file: {}", full_path.display()))?;
        }
    }

    match format {
        OutputFormat::Json => {
            let result = ScaffoldResult {
                success: true,
                bundle: bundle_name.to_string(),
                files_created: files,
                total_bytes,
                time_ms: elapsed.as_secs_f64() * 1000.0,
            };
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        OutputFormat::Table => {
            println!();
            if dry_run {
                println!("{} Dry run - scaffold preview:", style("👁").cyan());
            } else {
                println!("{} Scaffold created successfully!", style("✓").green());
            }
            println!();
            println!("  Bundle:      {}", bundle_name);
            println!("  Target:      {}", target.display());
            println!("  Files:       {}", outputs.len());
            println!("  Total size:  {} bytes", total_bytes);
            println!("  Time:        {:.2}ms", elapsed.as_secs_f64() * 1000.0);
            println!();
            println!("  Files {}:", if dry_run { "to create" } else { "created" });
            for file in &files {
                println!("    {}", style(file).green());
            }
        }
        OutputFormat::Simple => {
            for file in &files {
                println!("{}", file);
            }
        }
    }

    Ok(())
}

fn create_rust_crate_bundle() -> dx_generator::FusionBundle {
    use dx_generator::binary::BinaryTemplate;
    use dx_generator::{FusionBundle, FusionTemplate};

    FusionBundle::new("rust-crate")
        .with_description("Complete Rust crate scaffold")
        .add(FusionTemplate::new(
            "cargo-toml",
            "Cargo.toml",
            BinaryTemplate::builder("cargo-toml").build(),
        ))
        .add(FusionTemplate::new(
            "lib-rs",
            "src/lib.rs",
            BinaryTemplate::builder("lib-rs").build(),
        ))
        .add(FusionTemplate::new(
            "readme",
            "README.md",
            BinaryTemplate::builder("readme").build(),
        ))
}

fn create_react_component_bundle() -> dx_generator::FusionBundle {
    use dx_generator::binary::BinaryTemplate;
    use dx_generator::{FusionBundle, FusionTemplate};

    FusionBundle::new("react-component")
        .with_description("React component with tests and stories")
        .add(FusionTemplate::new(
            "component",
            "src/components/{name}/{name}.tsx",
            BinaryTemplate::builder("component").build(),
        ))
        .add(FusionTemplate::new(
            "test",
            "src/components/{name}/{name}.test.tsx",
            BinaryTemplate::builder("test").build(),
        ))
        .add(FusionTemplate::new(
            "index",
            "src/components/{name}/index.ts",
            BinaryTemplate::builder("index").build(),
        ))
}

// ============================================================================
// Watch Command
// ============================================================================

async fn run_watch(config: Option<PathBuf>, debounce_ms: u64) -> Result<()> {
    let config_path = config.unwrap_or_else(|| PathBuf::from("dx.toml"));

    println!("{} Starting watch mode...", style("👁").cyan());
    println!("  Config:   {}", config_path.display());
    println!("  Debounce: {}ms", debounce_ms);
    println!();
    println!("  Press Ctrl+C to stop");
    println!();

    // Note: Full watch implementation would use notify crate
    // For now, provide a placeholder that explains the feature
    println!("{} Watch mode requires file system watcher setup.", style("ℹ").blue());
    println!("  Configure hooks in dx.toml:");
    println!();
    println!("  [[generator.hooks]]");
    println!("  trigger = \"src/schemas/*.json\"");
    println!("  template = \"model\"");
    println!("  output = \"src/models/{{{{ name }}}}.rs\"");

    Ok(())
}

// ============================================================================
// Stats Command
// ============================================================================

async fn show_stats(reset: bool, format: &OutputFormat) -> Result<()> {
    use dx_generator::MetricsTracker;

    let mut tracker = MetricsTracker::new(".dx/stats.json");

    // Try to load existing stats
    if let Err(e) = tracker.load() {
        if !reset {
            eprintln!("{} Warning: Could not load stats: {}", style("⚠").yellow(), e);
        }
    }

    if reset {
        tracker.reset();
        tracker.save()?;
        println!("{} Statistics reset.", style("✓").green());
        return Ok(());
    }

    let metrics = tracker.metrics();

    match format {
        OutputFormat::Json => {
            let per_template: Vec<TemplateStatsInfo> = metrics
                .template_ids()
                .iter()
                .filter_map(|id| {
                    metrics.get_template_stats(id).map(|s| TemplateStatsInfo {
                        id: id.to_string(),
                        uses: s.uses,
                        total_bytes: s.total_bytes,
                        avg_time_ms: s.avg_time_us() as f64 / 1000.0,
                    })
                })
                .collect();

            let result = StatsResult {
                success: true,
                total_generations: metrics.total_generations,
                total_bytes: metrics.total_bytes,
                total_time_ms: metrics.total_time_us as f64 / 1000.0,
                cache_hit_rate: metrics.cache_hit_rate(),
                bytes_saved_patching: metrics.bytes_saved_patching,
                estimated_tokens_saved: metrics.estimated_tokens_saved,
                per_template,
            };
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        OutputFormat::Table => {
            println!();
            println!("{} Generation Statistics", style("📊").cyan());
            println!();
            println!("  Total generations:    {}", metrics.total_generations);
            println!("  Total bytes:          {}", format_bytes(metrics.total_bytes));
            println!("  Total time:           {:.2}ms", metrics.total_time_us as f64 / 1000.0);
            println!("  Cache hit rate:       {:.1}%", metrics.cache_hit_rate() * 100.0);
            println!("  Bytes saved (patch):  {}", format_bytes(metrics.bytes_saved_patching));
            println!("  Tokens saved:         ~{}", metrics.estimated_tokens_saved);

            if !metrics.per_template.is_empty() {
                println!();
                println!("  Per-template stats:");
                println!(
                    "    {:<20} {:>10} {:>15} {:>12}",
                    style("TEMPLATE").bold(),
                    style("USES").bold(),
                    style("BYTES").bold(),
                    style("AVG TIME").bold()
                );
                println!("    {}", "─".repeat(60));

                for id in metrics.template_ids() {
                    if let Some(stats) = metrics.get_template_stats(id) {
                        println!(
                            "    {:<20} {:>10} {:>15} {:>10.2}ms",
                            truncate(id, 18),
                            stats.uses,
                            format_bytes(stats.total_bytes),
                            stats.avg_time_us() as f64 / 1000.0
                        );
                    }
                }
            }
        }
        OutputFormat::Simple => {
            println!("generations:{}", metrics.total_generations);
            println!("bytes:{}", metrics.total_bytes);
            println!("time_ms:{:.2}", metrics.total_time_us as f64 / 1000.0);
            println!("tokens_saved:{}", metrics.estimated_tokens_saved);
        }
    }

    Ok(())
}

fn format_bytes(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{} B", bytes)
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}

// ============================================================================
// Registry Commands
// ============================================================================

async fn registry_search(query: &str, limit: usize, format: &OutputFormat) -> Result<()> {
    use dx_generator::TemplateRegistry;

    let mut registry = TemplateRegistry::new(".dx/templates")
        .with_search_path(dirs::home_dir().unwrap_or_default().join(".dx/templates"));

    registry.scan()?;

    let results: Vec<_> = registry.search(query).into_iter().take(limit).collect();

    match format {
        OutputFormat::Json => {
            let template_infos: Vec<TemplateInfo> = results
                .iter()
                .map(|t| TemplateInfo {
                    id: t.id.clone(),
                    name: t.name.clone(),
                    description: t.description.clone(),
                    version: t.version.clone(),
                    tags: t.tags.clone(),
                    parameters: t
                        .parameters
                        .iter()
                        .map(|p| ParameterInfo {
                            name: p.name.clone(),
                            value_type: p.value_type.clone(),
                            required: p.required,
                            default: p.default.clone(),
                        })
                        .collect(),
                })
                .collect();

            let result = RegistrySearchResult {
                success: true,
                total: template_infos.len(),
                results: template_infos,
            };
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        OutputFormat::Table => {
            println!();
            println!(
                "{} Found {} templates matching \"{}\"",
                style("🔍").cyan(),
                results.len(),
                query
            );
            println!();

            if results.is_empty() {
                println!("  No templates found.");
            } else {
                println!(
                    "{:<20} {:<30} {}",
                    style("ID").bold(),
                    style("NAME").bold(),
                    style("DESCRIPTION").bold()
                );
                println!("{}", "─".repeat(70));

                for t in &results {
                    println!(
                        "{:<20} {:<30} {}",
                        truncate(&t.id, 18),
                        truncate(&t.name, 28),
                        truncate(&t.description, 30)
                    );
                }
            }
        }
        OutputFormat::Simple => {
            for t in &results {
                println!("{}\t{}", t.id, t.name);
            }
        }
    }

    Ok(())
}

async fn registry_install(template: &str, target: Option<PathBuf>) -> Result<()> {
    let target_dir = target.unwrap_or_else(|| PathBuf::from(".dx/templates"));

    println!("{} Installing template: {}", style("⬇").cyan(), template);

    // Note: Full implementation would download from remote registry
    // For now, provide a placeholder
    println!("{} Remote registry not yet implemented.", style("ℹ").blue());
    println!("  Templates can be manually added to: {}", target_dir.display());

    Ok(())
}

async fn registry_publish(path: &PathBuf, skip_validation: bool) -> Result<()> {
    println!("{} Publishing template from: {}", style("⬆").cyan(), path.display());

    if !skip_validation {
        println!("  Validating template...");
        // Validation would happen here
    }

    // Note: Full implementation would publish to remote registry
    println!("{} Remote registry not yet implemented.", style("ℹ").blue());

    Ok(())
}

// ============================================================================
// Utilities
// ============================================================================

fn truncate(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else {
        format!("{}...", &s[..max_len.saturating_sub(3)])
    }
}
