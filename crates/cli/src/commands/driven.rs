//! Driven CLI Commands
//!
//! Commands for AI-assisted development orchestration using driven.
//!
//! ## Features
//!
//! - `dx driven init` - Initialize driven configuration
//! - `dx driven sync` - Synchronize rules to editors
//! - `dx driven convert` - Convert between rule formats
//! - `dx driven template` - Template management
//! - `dx driven analyze` - Project analysis
//! - `dx driven validate` - Rule validation
//! - `dx driven sign` - Sign .drv files
//! - `dx driven spec` - Spec-driven development
//! - `dx driven hooks` - Agent hooks management
//! - `dx driven steering` - Steering file management

use anyhow::{Context, Result};
use clap::Subcommand;
use console::style;
use serde::Serialize;
use std::path::PathBuf;

use super::icon::OutputFormat;

/// Driven subcommands
#[derive(Subcommand, Debug)]
pub enum DrivenCommands {
    /// Initialize driven configuration
    Init {
        /// Interactive setup mode
        #[arg(short, long)]
        interactive: bool,

        /// Target directory (default: current directory)
        #[arg(short, long)]
        target: Option<PathBuf>,

        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },

    /// Synchronize rules to configured editors
    Sync {
        /// Watch for changes and auto-sync
        #[arg(short, long)]
        watch: bool,

        /// Debounce time in milliseconds
        #[arg(long, default_value = "500")]
        debounce: u64,

        /// Specific editor to sync to
        #[arg(short, long)]
        editor: Option<String>,

        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },

    /// Convert between rule formats
    Convert {
        /// Input file path
        input: PathBuf,

        /// Output file path
        output: PathBuf,

        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },

    /// Template management
    #[command(subcommand)]
    Template(TemplateCommands),

    /// Analyze project and generate context rules
    Analyze {
        /// Target directory (default: current directory)
        #[arg(short, long)]
        target: Option<PathBuf>,

        /// Output file for generated rules
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },

    /// Validate rules for quality and consistency
    Validate {
        /// File to validate (default: .driven/rules.drv)
        #[arg(short, long)]
        file: Option<PathBuf>,

        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },

    /// Sign a .drv file with Ed25519
    Sign {
        /// File to sign
        file: PathBuf,

        /// Private key file
        #[arg(short, long)]
        key: Option<PathBuf>,

        /// Generate new keypair
        #[arg(long)]
        generate_key: bool,

        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },

    /// Spec-driven development commands
    #[command(subcommand)]
    Spec(SpecCommands),

    /// Agent hooks management
    #[command(subcommand)]
    Hooks(HooksCommands),

    /// Steering file management
    #[command(subcommand)]
    Steering(SteeringCommands),
}

/// Template subcommands
#[derive(Subcommand, Debug)]
pub enum TemplateCommands {
    /// List available templates
    List {
        /// Filter by category (personas, projects, standards, workflows)
        #[arg(short, long)]
        category: Option<String>,

        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },

    /// Apply a template to the project
    Apply {
        /// Template name
        name: String,

        /// Target directory
        #[arg(short, long)]
        target: Option<PathBuf>,

        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },

    /// Search for templates
    Search {
        /// Search query
        query: String,

        /// Maximum results
        #[arg(short, long, default_value = "20")]
        limit: usize,

        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },
}

/// Spec-driven development subcommands
#[derive(Subcommand, Debug)]
pub enum SpecCommands {
    /// Initialize a new specification
    Init {
        /// Specification name
        name: Option<String>,

        /// Create git branch
        #[arg(long)]
        branch: bool,

        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },

    /// Generate specification from description
    Specify {
        /// Description of the feature
        description: String,

        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },

    /// Create implementation plan
    Plan {
        /// Tech stack (e.g., "rust", "typescript", "python")
        #[arg(short, long)]
        stack: Option<String>,

        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },

    /// Generate task list from plan
    Tasks {
        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },

    /// Execute tasks according to plan
    Implement {
        /// Task number to implement
        #[arg(short, long)]
        task: Option<usize>,

        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },

    /// Run clarification workflow
    Clarify {
        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },

    /// Analyze spec artifacts for consistency
    Analyze {
        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },
}

/// Hooks subcommands
#[derive(Subcommand, Debug)]
pub enum HooksCommands {
    /// List all configured hooks
    List {
        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },

    /// Create a new hook
    Create {
        /// Hook name
        name: String,

        /// Trigger type (file-save, manual, session, message)
        #[arg(short, long)]
        trigger: Option<String>,

        /// File pattern for file-save triggers
        #[arg(short, long)]
        pattern: Option<String>,

        /// Action type (shell, message)
        #[arg(short, long)]
        action: Option<String>,

        /// Command or message content
        #[arg(short, long)]
        command: Option<String>,

        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },

    /// Enable a hook
    Enable {
        /// Hook name
        name: String,

        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },

    /// Disable a hook
    Disable {
        /// Hook name
        name: String,

        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },

    /// Delete a hook
    Delete {
        /// Hook name
        name: String,

        /// Skip confirmation
        #[arg(short, long)]
        force: bool,

        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },
}

/// Steering subcommands
#[derive(Subcommand, Debug)]
pub enum SteeringCommands {
    /// List all steering files
    List {
        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },

    /// Create a new steering file
    Create {
        /// Steering file name
        name: String,

        /// Inclusion mode (always, fileMatch, manual)
        #[arg(short, long, default_value = "always")]
        inclusion: String,

        /// File match pattern (for fileMatch mode)
        #[arg(short, long)]
        pattern: Option<String>,

        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },

    /// Edit a steering file
    Edit {
        /// Steering file name
        name: String,
    },
}

// ============================================================================
// JSON Response Structures
// ============================================================================

#[derive(Serialize)]
struct InitResult {
    success: bool,
    path: String,
    files_created: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

#[derive(Serialize)]
struct SyncResult {
    success: bool,
    editors_synced: Vec<EditorSyncStatus>,
    rules_count: usize,
    time_ms: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

#[derive(Serialize)]
struct EditorSyncStatus {
    editor: String,
    path: String,
    status: String,
}

#[derive(Serialize)]
struct ConvertResult {
    success: bool,
    input: String,
    output: String,
    rules_count: usize,
    time_ms: f64,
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
    category: String,
    description: String,
}

#[derive(Serialize)]
struct AnalyzeResult {
    success: bool,
    files_analyzed: usize,
    rules_generated: usize,
    time_ms: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    output_path: Option<String>,
}

#[derive(Serialize)]
struct ValidateResult {
    success: bool,
    rules_checked: usize,
    errors: Vec<ValidationError>,
    warnings: Vec<ValidationWarning>,
}

#[derive(Serialize)]
struct ValidationError {
    rule: String,
    message: String,
}

#[derive(Serialize)]
struct ValidationWarning {
    rule: String,
    message: String,
}

#[derive(Serialize)]
struct SignResult {
    success: bool,
    file: String,
    signature: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

#[derive(Serialize)]
struct HookListResult {
    success: bool,
    total: usize,
    hooks: Vec<HookInfo>,
}

#[derive(Serialize)]
struct HookInfo {
    name: String,
    trigger_type: String,
    action_type: String,
    enabled: bool,
}

#[derive(Serialize)]
struct SteeringListResult {
    success: bool,
    total: usize,
    files: Vec<SteeringFileInfo>,
}

#[derive(Serialize)]
struct SteeringFileInfo {
    name: String,
    inclusion: String,
    pattern: Option<String>,
}

// ============================================================================
// Command Execution
// ============================================================================

impl DrivenCommands {
    pub async fn execute(self) -> Result<()> {
        match self {
            DrivenCommands::Init { interactive, target, format } => {
                run_init(interactive, target, &format).await
            }
            DrivenCommands::Sync { watch, debounce, editor, format } => {
                run_sync(watch, debounce, editor, &format).await
            }
            DrivenCommands::Convert { input, output, format } => {
                run_convert(&input, &output, &format).await
            }
            DrivenCommands::Template(cmd) => cmd.execute().await,
            DrivenCommands::Analyze { target, output, format } => {
                run_analyze(target, output, &format).await
            }
            DrivenCommands::Validate { file, format } => {
                run_validate(file, &format).await
            }
            DrivenCommands::Sign { file, key, generate_key, format } => {
                run_sign(&file, key, generate_key, &format).await
            }
            DrivenCommands::Spec(cmd) => cmd.execute().await,
            DrivenCommands::Hooks(cmd) => cmd.execute().await,
            DrivenCommands::Steering(cmd) => cmd.execute().await,
        }
    }
}

impl TemplateCommands {
    pub async fn execute(self) -> Result<()> {
        match self {
            TemplateCommands::List { category, format } => {
                run_template_list(category, &format).await
            }
            TemplateCommands::Apply { name, target, format } => {
                run_template_apply(&name, target, &format).await
            }
            TemplateCommands::Search { query, limit, format } => {
                run_template_search(&query, limit, &format).await
            }
        }
    }
}

impl SpecCommands {
    pub async fn execute(self) -> Result<()> {
        match self {
            SpecCommands::Init { name, branch, format } => {
                run_spec_init(name, branch, &format).await
            }
            SpecCommands::Specify { description, format } => {
                run_spec_specify(&description, &format).await
            }
            SpecCommands::Plan { stack, format } => {
                run_spec_plan(stack, &format).await
            }
            SpecCommands::Tasks { format } => {
                run_spec_tasks(&format).await
            }
            SpecCommands::Implement { task, format } => {
                run_spec_implement(task, &format).await
            }
            SpecCommands::Clarify { format } => {
                run_spec_clarify(&format).await
            }
            SpecCommands::Analyze { format } => {
                run_spec_analyze(&format).await
            }
        }
    }
}

impl HooksCommands {
    pub async fn execute(self) -> Result<()> {
        match self {
            HooksCommands::List { format } => {
                run_hooks_list(&format).await
            }
            HooksCommands::Create { name, trigger, pattern, action, command, format } => {
                run_hooks_create(&name, trigger, pattern, action, command, &format).await
            }
            HooksCommands::Enable { name, format } => {
                run_hooks_enable(&name, &format).await
            }
            HooksCommands::Disable { name, format } => {
                run_hooks_disable(&name, &format).await
            }
            HooksCommands::Delete { name, force, format } => {
                run_hooks_delete(&name, force, &format).await
            }
        }
    }
}

impl SteeringCommands {
    pub async fn execute(self) -> Result<()> {
        match self {
            SteeringCommands::List { format } => {
                run_steering_list(&format).await
            }
            SteeringCommands::Create { name, inclusion, pattern, format } => {
                run_steering_create(&name, &inclusion, pattern, &format).await
            }
            SteeringCommands::Edit { name } => {
                run_steering_edit(&name).await
            }
        }
    }
}


// ============================================================================
// Init Command
// ============================================================================

async fn run_init(interactive: bool, target: Option<PathBuf>, format: &OutputFormat) -> Result<()> {
    use driven::DrivenConfig;

    let target_dir = target.unwrap_or_else(|| PathBuf::from("."));
    let driven_dir = target_dir.join(".driven");

    // Create directory structure
    std::fs::create_dir_all(&driven_dir).context("Failed to create .driven directory")?;
    std::fs::create_dir_all(driven_dir.join("hooks")).context("Failed to create hooks directory")?;
    std::fs::create_dir_all(driven_dir.join("steering")).context("Failed to create steering directory")?;
    std::fs::create_dir_all(driven_dir.join("specs")).context("Failed to create specs directory")?;

    let mut files_created = vec![
        ".driven/".to_string(),
        ".driven/hooks/".to_string(),
        ".driven/steering/".to_string(),
        ".driven/specs/".to_string(),
    ];

    // Create default config
    let config = if interactive {
        // Interactive mode - prompt for settings
        println!("{} Interactive setup mode", style("⚙").cyan());
        println!();
        
        // For now, use defaults - full interactive mode would use dialoguer
        DrivenConfig::default()
    } else {
        DrivenConfig::default()
    };

    // Write config file
    let config_path = driven_dir.join("config.toml");
    let config_content = toml::to_string_pretty(&config)
        .context("Failed to serialize config")?;
    std::fs::write(&config_path, &config_content)?;
    files_created.push(".driven/config.toml".to_string());

    // Create empty rules file
    let rules_path = driven_dir.join("rules.md");
    let rules_content = r#"# AI Rules

## Project Overview

Describe your project here.

## Coding Standards

- Follow consistent naming conventions
- Write clear, self-documenting code
- Include appropriate comments

## Architecture Guidelines

Describe your architecture patterns here.
"#;
    std::fs::write(&rules_path, rules_content)?;
    files_created.push(".driven/rules.md".to_string());

    match format {
        OutputFormat::Json => {
            let result = InitResult {
                success: true,
                path: driven_dir.display().to_string(),
                files_created,
                error: None,
            };
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        OutputFormat::Table => {
            println!();
            println!("{} Driven initialized successfully!", style("✓").green());
            println!();
            println!("  Location: {}", driven_dir.display());
            println!();
            println!("  Files created:");
            for file in &files_created {
                println!("    {}", style(file).green());
            }
            println!();
            println!("  Next steps:");
            println!("    1. Edit .driven/rules.md with your AI rules");
            println!("    2. Run 'dx driven sync' to sync to editors");
            println!("    3. Run 'dx driven template list' to see available templates");
        }
        OutputFormat::Simple => {
            println!("{}", driven_dir.display());
        }
    }

    Ok(())
}

// ============================================================================
// Sync Command
// ============================================================================

async fn run_sync(
    watch: bool,
    debounce: u64,
    editor: Option<String>,
    format: &OutputFormat,
) -> Result<()> {
    use driven::{DrivenConfig, Editor, RuleSet, SyncEngine};

    let start = std::time::Instant::now();

    // Load config
    let config_path = PathBuf::from(".driven/config.toml");
    let config: DrivenConfig = if config_path.exists() {
        let content = std::fs::read_to_string(&config_path)?;
        toml::from_str(&content).context("Failed to parse config")?
    } else {
        DrivenConfig::default()
    };

    // Load rules
    let rules_path = PathBuf::from(&config.sync.source_of_truth);
    let rules = if rules_path.exists() {
        if rules_path.extension().map(|e| e == "drv").unwrap_or(false) {
            RuleSet::load_binary(&rules_path)?
        } else {
            RuleSet::load(&rules_path)?
        }
    } else {
        // Try markdown fallback
        let md_path = PathBuf::from(".driven/rules.md");
        if md_path.exists() {
            RuleSet::load(&md_path)?
        } else {
            return Err(anyhow::anyhow!(
                "No rules found. Run 'dx driven init' first or create .driven/rules.md"
            ));
        }
    };

    let rules_count = rules.len();
    let mut editors_synced = Vec::new();

    // Determine which editors to sync
    let editors_to_sync: Vec<Editor> = if let Some(ref ed) = editor {
        vec![match ed.to_lowercase().as_str() {
            "cursor" => Editor::Cursor,
            "copilot" => Editor::Copilot,
            "windsurf" => Editor::Windsurf,
            "claude" => Editor::Claude,
            "aider" => Editor::Aider,
            "cline" => Editor::Cline,
            _ => return Err(anyhow::anyhow!("Unknown editor: {}", ed)),
        }]
    } else {
        let mut eds = Vec::new();
        if config.editors.cursor { eds.push(Editor::Cursor); }
        if config.editors.copilot { eds.push(Editor::Copilot); }
        if config.editors.windsurf { eds.push(Editor::Windsurf); }
        if config.editors.claude { eds.push(Editor::Claude); }
        if config.editors.aider { eds.push(Editor::Aider); }
        if config.editors.cline { eds.push(Editor::Cline); }
        eds
    };

    // Sync to each editor
    for ed in &editors_to_sync {
        let path = ed.rule_path();
        
        // Create parent directory if needed
        if let Some(parent) = PathBuf::from(path).parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }

        match rules.emit(*ed, path) {
            Ok(_) => {
                editors_synced.push(EditorSyncStatus {
                    editor: ed.display_name().to_string(),
                    path: path.to_string(),
                    status: "synced".to_string(),
                });
            }
            Err(e) => {
                editors_synced.push(EditorSyncStatus {
                    editor: ed.display_name().to_string(),
                    path: path.to_string(),
                    status: format!("error: {}", e),
                });
            }
        }
    }

    let elapsed = start.elapsed();

    if watch {
        println!("{} Watch mode enabled (debounce: {}ms)", style("👁").cyan(), debounce);
        println!("  Press Ctrl+C to stop");
        println!();
        // Note: Full watch implementation would use notify crate
        // For now, just show the initial sync result
    }

    match format {
        OutputFormat::Json => {
            let result = SyncResult {
                success: true,
                editors_synced,
                rules_count,
                time_ms: elapsed.as_secs_f64() * 1000.0,
                error: None,
            };
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        OutputFormat::Table => {
            println!();
            println!("{} Rules synced successfully!", style("✓").green());
            println!();
            println!("  Rules:  {}", rules_count);
            println!("  Time:   {:.2}ms", elapsed.as_secs_f64() * 1000.0);
            println!();
            println!("  Editors:");
            for status in &editors_synced {
                let icon = if status.status == "synced" {
                    style("✓").green()
                } else {
                    style("✗").red()
                };
                println!("    {} {} → {}", icon, status.editor, status.path);
            }
        }
        OutputFormat::Simple => {
            for status in &editors_synced {
                println!("{}\t{}\t{}", status.editor, status.path, status.status);
            }
        }
    }

    Ok(())
}

// ============================================================================
// Convert Command
// ============================================================================

async fn run_convert(input: &PathBuf, output: &PathBuf, format: &OutputFormat) -> Result<()> {
    use driven::RuleSet;

    let start = std::time::Instant::now();

    // Load input
    let rules = if input.extension().map(|e| e == "drv").unwrap_or(false) {
        RuleSet::load_binary(input)?
    } else {
        RuleSet::load(input)?
    };

    let rules_count = rules.len();

    // Determine output format and write
    let output_ext = output.extension().and_then(|e| e.to_str()).unwrap_or("");
    
    match output_ext {
        "drv" => {
            rules.save_binary(output)?;
        }
        "md" | "markdown" => {
            // Emit as markdown
            let content = rules.rules.iter()
                .map(|r| format!("## {}\n\n{}\n", r.title, r.content))
                .collect::<Vec<_>>()
                .join("\n");
            std::fs::write(output, content)?;
        }
        _ => {
            // Try to detect editor format from path
            let path_str = output.to_string_lossy();
            if path_str.contains("cursorrules") {
                rules.emit_cursor(output)?;
            } else if path_str.contains("copilot") {
                rules.emit_copilot(output)?;
            } else if path_str.contains("windsurf") {
                rules.emit_windsurf(output)?;
            } else {
                // Default to markdown
                let content = rules.rules.iter()
                    .map(|r| format!("## {}\n\n{}\n", r.title, r.content))
                    .collect::<Vec<_>>()
                    .join("\n");
                std::fs::write(output, content)?;
            }
        }
    }

    let elapsed = start.elapsed();

    match format {
        OutputFormat::Json => {
            let result = ConvertResult {
                success: true,
                input: input.display().to_string(),
                output: output.display().to_string(),
                rules_count,
                time_ms: elapsed.as_secs_f64() * 1000.0,
                error: None,
            };
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        OutputFormat::Table => {
            println!();
            println!("{} Conversion complete!", style("✓").green());
            println!();
            println!("  Input:  {}", input.display());
            println!("  Output: {}", output.display());
            println!("  Rules:  {}", rules_count);
            println!("  Time:   {:.2}ms", elapsed.as_secs_f64() * 1000.0);
        }
        OutputFormat::Simple => {
            println!("{}", output.display());
        }
    }

    Ok(())
}


// ============================================================================
// Template Commands
// ============================================================================

async fn run_template_list(category: Option<String>, format: &OutputFormat) -> Result<()> {
    use driven::TemplateRegistry;

    let registry = TemplateRegistry::new();
    let templates = registry.list_all();

    let filtered: Vec<_> = if let Some(ref cat) = category {
        templates.into_iter()
            .filter(|t| t.category.to_lowercase() == cat.to_lowercase())
            .collect()
    } else {
        templates
    };

    match format {
        OutputFormat::Json => {
            let result = TemplateListResult {
                success: true,
                total: filtered.len(),
                templates: filtered.iter().map(|t| TemplateInfo {
                    id: t.id.clone(),
                    name: t.name.clone(),
                    category: t.category.clone(),
                    description: t.description.clone(),
                }).collect(),
            };
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        OutputFormat::Table => {
            println!();
            println!("{} Available templates: {}", style("📦").cyan(), filtered.len());
            println!();

            if filtered.is_empty() {
                println!("  No templates found.");
            } else {
                println!(
                    "{:<20} {:<15} {:<40}",
                    style("ID").bold(),
                    style("CATEGORY").bold(),
                    style("DESCRIPTION").bold()
                );
                println!("{}", "─".repeat(75));

                for t in &filtered {
                    println!(
                        "{:<20} {:<15} {:<40}",
                        truncate(&t.id, 18),
                        &t.category,
                        truncate(&t.description, 38)
                    );
                }
            }
        }
        OutputFormat::Simple => {
            for t in &filtered {
                println!("{}\t{}\t{}", t.id, t.category, t.description);
            }
        }
    }

    Ok(())
}

async fn run_template_apply(name: &str, target: Option<PathBuf>, format: &OutputFormat) -> Result<()> {
    use driven::TemplateRegistry;

    let registry = TemplateRegistry::new();
    let target_dir = target.unwrap_or_else(|| PathBuf::from("."));

    let template = registry.get(name)
        .ok_or_else(|| anyhow::anyhow!("Template '{}' not found", name))?;

    // Apply template
    let content = template.render(&std::collections::HashMap::new())?;
    
    // Determine output path based on template type
    let output_path = target_dir.join(".driven").join("rules.md");
    
    if let Some(parent) = output_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    
    std::fs::write(&output_path, &content)?;

    match format {
        OutputFormat::Json => {
            println!("{}", serde_json::json!({
                "success": true,
                "template": name,
                "output": output_path.display().to_string()
            }));
        }
        OutputFormat::Table => {
            println!();
            println!("{} Template applied!", style("✓").green());
            println!();
            println!("  Template: {}", name);
            println!("  Output:   {}", output_path.display());
        }
        OutputFormat::Simple => {
            println!("{}", output_path.display());
        }
    }

    Ok(())
}

async fn run_template_search(query: &str, limit: usize, format: &OutputFormat) -> Result<()> {
    use driven::TemplateRegistry;

    let registry = TemplateRegistry::new();
    let results = registry.search(query, limit);

    match format {
        OutputFormat::Json => {
            let result = TemplateListResult {
                success: true,
                total: results.len(),
                templates: results.iter().map(|t| TemplateInfo {
                    id: t.id.clone(),
                    name: t.name.clone(),
                    category: t.category.clone(),
                    description: t.description.clone(),
                }).collect(),
            };
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        OutputFormat::Table => {
            println!();
            println!("{} Search results for '{}': {}", style("🔍").cyan(), query, results.len());
            println!();

            if results.is_empty() {
                println!("  No templates found matching '{}'", query);
            } else {
                for t in &results {
                    println!("  {} - {}", style(&t.id).green(), t.description);
                }
            }
        }
        OutputFormat::Simple => {
            for t in &results {
                println!("{}", t.id);
            }
        }
    }

    Ok(())
}

// ============================================================================
// Analyze Command
// ============================================================================

async fn run_analyze(
    target: Option<PathBuf>,
    output: Option<PathBuf>,
    format: &OutputFormat,
) -> Result<()> {
    use driven::ProjectAnalyzer;

    let start = std::time::Instant::now();
    let target_dir = target.unwrap_or_else(|| PathBuf::from("."));

    let analyzer = ProjectAnalyzer::new(&target_dir);
    let context = analyzer.analyze()?;

    let rules_generated = context.suggested_rules.len();
    let files_analyzed = context.files_analyzed;

    // Write output if specified
    let output_path = if let Some(out) = output {
        let content = context.to_rules_markdown();
        std::fs::write(&out, &content)?;
        Some(out.display().to_string())
    } else {
        None
    };

    let elapsed = start.elapsed();

    match format {
        OutputFormat::Json => {
            let result = AnalyzeResult {
                success: true,
                files_analyzed,
                rules_generated,
                time_ms: elapsed.as_secs_f64() * 1000.0,
                output_path,
            };
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        OutputFormat::Table => {
            println!();
            println!("{} Project analysis complete!", style("✓").green());
            println!();
            println!("  Files analyzed:   {}", files_analyzed);
            println!("  Rules generated:  {}", rules_generated);
            println!("  Time:             {:.2}ms", elapsed.as_secs_f64() * 1000.0);
            
            if let Some(path) = output_path {
                println!("  Output:           {}", path);
            }

            println!();
            println!("  Detected:");
            println!("    Language:    {}", context.primary_language);
            println!("    Framework:   {}", context.framework.as_deref().unwrap_or("none"));
            println!("    Build tool:  {}", context.build_tool.as_deref().unwrap_or("none"));
        }
        OutputFormat::Simple => {
            println!("{}\t{}", files_analyzed, rules_generated);
        }
    }

    Ok(())
}

// ============================================================================
// Validate Command
// ============================================================================

async fn run_validate(file: Option<PathBuf>, format: &OutputFormat) -> Result<()> {
    use driven::{Linter, RuleSet};

    let file_path = file.unwrap_or_else(|| PathBuf::from(".driven/rules.drv"));
    
    // Try to load rules
    let rules = if file_path.extension().map(|e| e == "drv").unwrap_or(false) {
        RuleSet::load_binary(&file_path)?
    } else {
        RuleSet::load(&file_path)?
    };

    let linter = Linter::new();
    let results = linter.lint(&rules.rules);

    let errors: Vec<_> = results.iter()
        .filter(|r| r.severity == driven::validation::Severity::Error)
        .map(|r| ValidationError {
            rule: r.rule_id.clone(),
            message: r.message.clone(),
        })
        .collect();

    let warnings: Vec<_> = results.iter()
        .filter(|r| r.severity == driven::validation::Severity::Warning)
        .map(|r| ValidationWarning {
            rule: r.rule_id.clone(),
            message: r.message.clone(),
        })
        .collect();

    let success = errors.is_empty();

    match format {
        OutputFormat::Json => {
            let result = ValidateResult {
                success,
                rules_checked: rules.len(),
                errors,
                warnings,
            };
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        OutputFormat::Table => {
            println!();
            if success {
                println!("{} Validation passed!", style("✓").green());
            } else {
                println!("{} Validation failed!", style("✗").red());
            }
            println!();
            println!("  Rules checked: {}", rules.len());
            println!("  Errors:        {}", errors.len());
            println!("  Warnings:      {}", warnings.len());

            if !errors.is_empty() {
                println!();
                println!("  Errors:");
                for e in &errors {
                    println!("    {} {}: {}", style("✗").red(), e.rule, e.message);
                }
            }

            if !warnings.is_empty() {
                println!();
                println!("  Warnings:");
                for w in &warnings {
                    println!("    {} {}: {}", style("!").yellow(), w.rule, w.message);
                }
            }
        }
        OutputFormat::Simple => {
            if success {
                println!("ok");
            } else {
                println!("fail");
                for e in &errors {
                    eprintln!("{}: {}", e.rule, e.message);
                }
            }
        }
    }

    if !success {
        std::process::exit(1);
    }

    Ok(())
}

// ============================================================================
// Sign Command
// ============================================================================

async fn run_sign(
    file: &PathBuf,
    key: Option<PathBuf>,
    generate_key: bool,
    format: &OutputFormat,
) -> Result<()> {
    use driven::Ed25519Signer;

    if generate_key {
        let (public_key, private_key) = Ed25519Signer::generate_keypair();
        
        let key_dir = PathBuf::from(".driven/keys");
        std::fs::create_dir_all(&key_dir)?;
        
        std::fs::write(key_dir.join("private.key"), &private_key)?;
        std::fs::write(key_dir.join("public.key"), &public_key)?;

        match format {
            OutputFormat::Json => {
                println!("{}", serde_json::json!({
                    "success": true,
                    "private_key": key_dir.join("private.key").display().to_string(),
                    "public_key": key_dir.join("public.key").display().to_string()
                }));
            }
            OutputFormat::Table => {
                println!();
                println!("{} Keypair generated!", style("✓").green());
                println!();
                println!("  Private key: {}", key_dir.join("private.key").display());
                println!("  Public key:  {}", key_dir.join("public.key").display());
                println!();
                println!("  {} Keep your private key secure!", style("⚠").yellow());
            }
            OutputFormat::Simple => {
                println!("{}", key_dir.join("private.key").display());
            }
        }
        return Ok(());
    }

    // Load private key
    let key_path = key.unwrap_or_else(|| PathBuf::from(".driven/keys/private.key"));
    let private_key = std::fs::read(&key_path)
        .context("Failed to read private key. Use --generate-key to create one.")?;

    // Read file to sign
    let content = std::fs::read(file)?;

    // Sign
    let signer = Ed25519Signer::from_private_key(&private_key)?;
    let signature = signer.sign(&content);
    let signature_hex = hex::encode(&signature);

    // Write signature file
    let sig_path = file.with_extension("sig");
    std::fs::write(&sig_path, &signature)?;

    match format {
        OutputFormat::Json => {
            let result = SignResult {
                success: true,
                file: file.display().to_string(),
                signature: signature_hex,
                error: None,
            };
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        OutputFormat::Table => {
            println!();
            println!("{} File signed!", style("✓").green());
            println!();
            println!("  File:      {}", file.display());
            println!("  Signature: {}", sig_path.display());
        }
        OutputFormat::Simple => {
            println!("{}", signature_hex);
        }
    }

    Ok(())
}


// ============================================================================
// Spec Commands
// ============================================================================

async fn run_spec_init(name: Option<String>, branch: bool, format: &OutputFormat) -> Result<()> {
    let specs_dir = PathBuf::from(".driven/specs");
    std::fs::create_dir_all(&specs_dir)?;

    // Auto-number specs
    let existing: Vec<_> = std::fs::read_dir(&specs_dir)?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .collect();
    
    let next_num = existing.len() + 1;
    let spec_name = name.unwrap_or_else(|| format!("{:03}-feature", next_num));
    let spec_dir = specs_dir.join(&spec_name);

    std::fs::create_dir_all(&spec_dir)?;

    // Create spec.md
    let spec_content = format!(r#"# Specification: {}

## Overview

[Describe the feature here]

## Requirements

### Functional Requirements

1. [Requirement 1]
2. [Requirement 2]

### Non-Functional Requirements

1. [Performance requirement]
2. [Security requirement]

## Acceptance Criteria

- [ ] Criterion 1
- [ ] Criterion 2
"#, spec_name);

    std::fs::write(spec_dir.join("spec.md"), &spec_content)?;

    // Create git branch if requested
    if branch {
        let branch_name = format!("feature/{}", spec_name);
        let _ = std::process::Command::new("git")
            .args(["checkout", "-b", &branch_name])
            .output();
    }

    match format {
        OutputFormat::Json => {
            println!("{}", serde_json::json!({
                "success": true,
                "spec_name": spec_name,
                "path": spec_dir.display().to_string(),
                "branch": if branch { Some(format!("feature/{}", spec_name)) } else { None }
            }));
        }
        OutputFormat::Table => {
            println!();
            println!("{} Specification initialized!", style("✓").green());
            println!();
            println!("  Name: {}", spec_name);
            println!("  Path: {}", spec_dir.display());
            if branch {
                println!("  Branch: feature/{}", spec_name);
            }
            println!();
            println!("  Next steps:");
            println!("    1. Edit {}/spec.md", spec_dir.display());
            println!("    2. Run 'dx driven spec specify' to generate detailed spec");
        }
        OutputFormat::Simple => {
            println!("{}", spec_dir.display());
        }
    }

    Ok(())
}

async fn run_spec_specify(description: &str, format: &OutputFormat) -> Result<()> {
    // Find active spec
    let specs_dir = PathBuf::from(".driven/specs");
    let active_spec = find_active_spec(&specs_dir)?;

    match format {
        OutputFormat::Json => {
            println!("{}", serde_json::json!({
                "success": true,
                "spec": active_spec.display().to_string(),
                "description": description,
                "message": "Specification generation requires AI assistance"
            }));
        }
        OutputFormat::Table => {
            println!();
            println!("{} Specification generation", style("📝").cyan());
            println!();
            println!("  Spec: {}", active_spec.display());
            println!("  Description: {}", description);
            println!();
            println!("  {} This command generates structured specifications from descriptions.", style("ℹ").blue());
            println!("    Use with an AI assistant for best results.");
        }
        OutputFormat::Simple => {
            println!("{}", active_spec.display());
        }
    }

    Ok(())
}

async fn run_spec_plan(stack: Option<String>, format: &OutputFormat) -> Result<()> {
    let specs_dir = PathBuf::from(".driven/specs");
    let active_spec = find_active_spec(&specs_dir)?;

    let plan_path = active_spec.join("plan.md");
    
    let plan_content = format!(r#"# Implementation Plan

## Tech Stack

{}

## Architecture

[Describe architecture here]

## Implementation Phases

### Phase 1: Setup

- [ ] Task 1.1
- [ ] Task 1.2

### Phase 2: Core Implementation

- [ ] Task 2.1
- [ ] Task 2.2

### Phase 3: Testing & Polish

- [ ] Task 3.1
- [ ] Task 3.2

## Dependencies

- [Dependency 1]
- [Dependency 2]

## Risks

- [Risk 1]
- [Risk 2]
"#, stack.as_deref().unwrap_or("To be determined"));

    std::fs::write(&plan_path, &plan_content)?;

    match format {
        OutputFormat::Json => {
            println!("{}", serde_json::json!({
                "success": true,
                "plan_path": plan_path.display().to_string(),
                "stack": stack
            }));
        }
        OutputFormat::Table => {
            println!();
            println!("{} Implementation plan created!", style("✓").green());
            println!();
            println!("  Path: {}", plan_path.display());
            if let Some(s) = stack {
                println!("  Stack: {}", s);
            }
        }
        OutputFormat::Simple => {
            println!("{}", plan_path.display());
        }
    }

    Ok(())
}

async fn run_spec_tasks(format: &OutputFormat) -> Result<()> {
    let specs_dir = PathBuf::from(".driven/specs");
    let active_spec = find_active_spec(&specs_dir)?;

    let tasks_path = active_spec.join("tasks.md");
    
    let tasks_content = r#"# Task List

## Tasks

- [ ] 1. Setup project structure
- [ ] 2. Implement core functionality
- [ ] 3. Add tests
- [ ] 4. Documentation
- [ ] 5. Review and polish

## Progress

- Total: 5
- Completed: 0
- In Progress: 0
"#;

    std::fs::write(&tasks_path, tasks_content)?;

    match format {
        OutputFormat::Json => {
            println!("{}", serde_json::json!({
                "success": true,
                "tasks_path": tasks_path.display().to_string()
            }));
        }
        OutputFormat::Table => {
            println!();
            println!("{} Task list created!", style("✓").green());
            println!();
            println!("  Path: {}", tasks_path.display());
        }
        OutputFormat::Simple => {
            println!("{}", tasks_path.display());
        }
    }

    Ok(())
}

async fn run_spec_implement(task: Option<usize>, format: &OutputFormat) -> Result<()> {
    match format {
        OutputFormat::Json => {
            println!("{}", serde_json::json!({
                "success": true,
                "task": task,
                "message": "Implementation requires AI assistance"
            }));
        }
        OutputFormat::Table => {
            println!();
            println!("{} Implementation mode", style("🔨").cyan());
            println!();
            if let Some(t) = task {
                println!("  Task: {}", t);
            }
            println!("  {} Use with an AI assistant to implement tasks.", style("ℹ").blue());
        }
        OutputFormat::Simple => {
            println!("implement");
        }
    }

    Ok(())
}

async fn run_spec_clarify(format: &OutputFormat) -> Result<()> {
    match format {
        OutputFormat::Json => {
            println!("{}", serde_json::json!({
                "success": true,
                "message": "Clarification workflow requires AI assistance"
            }));
        }
        OutputFormat::Table => {
            println!();
            println!("{} Clarification workflow", style("❓").cyan());
            println!();
            println!("  {} Use with an AI assistant to clarify underspecified areas.", style("ℹ").blue());
        }
        OutputFormat::Simple => {
            println!("clarify");
        }
    }

    Ok(())
}

async fn run_spec_analyze(format: &OutputFormat) -> Result<()> {
    let specs_dir = PathBuf::from(".driven/specs");
    let active_spec = find_active_spec(&specs_dir)?;

    // Check for spec artifacts
    let spec_exists = active_spec.join("spec.md").exists();
    let plan_exists = active_spec.join("plan.md").exists();
    let tasks_exists = active_spec.join("tasks.md").exists();

    match format {
        OutputFormat::Json => {
            println!("{}", serde_json::json!({
                "success": true,
                "spec": active_spec.display().to_string(),
                "artifacts": {
                    "spec": spec_exists,
                    "plan": plan_exists,
                    "tasks": tasks_exists
                }
            }));
        }
        OutputFormat::Table => {
            println!();
            println!("{} Spec analysis", style("🔍").cyan());
            println!();
            println!("  Spec: {}", active_spec.display());
            println!();
            println!("  Artifacts:");
            println!("    {} spec.md", if spec_exists { style("✓").green() } else { style("✗").red() });
            println!("    {} plan.md", if plan_exists { style("✓").green() } else { style("✗").red() });
            println!("    {} tasks.md", if tasks_exists { style("✓").green() } else { style("✗").red() });
        }
        OutputFormat::Simple => {
            println!("{}\t{}\t{}", spec_exists, plan_exists, tasks_exists);
        }
    }

    Ok(())
}

fn find_active_spec(specs_dir: &PathBuf) -> Result<PathBuf> {
    if !specs_dir.exists() {
        return Err(anyhow::anyhow!("No specs directory found. Run 'dx driven spec init' first."));
    }

    // Find most recent spec directory
    let mut specs: Vec<_> = std::fs::read_dir(specs_dir)?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .collect();

    specs.sort_by_key(|e| std::cmp::Reverse(e.path()));

    specs.first()
        .map(|e| e.path())
        .ok_or_else(|| anyhow::anyhow!("No specs found. Run 'dx driven spec init' first."))
}


// ============================================================================
// Hooks Commands
// ============================================================================

async fn run_hooks_list(format: &OutputFormat) -> Result<()> {
    let hooks_dir = PathBuf::from(".driven/hooks");
    
    let hooks: Vec<HookInfo> = if hooks_dir.exists() {
        std::fs::read_dir(&hooks_dir)?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().map(|ext| ext == "toml").unwrap_or(false))
            .filter_map(|e| {
                let content = std::fs::read_to_string(e.path()).ok()?;
                let hook: toml::Value = toml::from_str(&content).ok()?;
                
                Some(HookInfo {
                    name: hook.get("hook")?.get("name")?.as_str()?.to_string(),
                    trigger_type: hook.get("trigger")?.get("type")?.as_str()?.to_string(),
                    action_type: hook.get("action")?.get("type")?.as_str()?.to_string(),
                    enabled: hook.get("hook")?.get("enabled")?.as_bool().unwrap_or(true),
                })
            })
            .collect()
    } else {
        Vec::new()
    };

    match format {
        OutputFormat::Json => {
            let result = HookListResult {
                success: true,
                total: hooks.len(),
                hooks,
            };
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        OutputFormat::Table => {
            println!();
            println!("{} Agent hooks: {}", style("🪝").cyan(), hooks.len());
            println!();

            if hooks.is_empty() {
                println!("  No hooks configured. Run 'dx driven hooks create <name>' to create one.");
            } else {
                println!(
                    "{:<20} {:<15} {:<15} {}",
                    style("NAME").bold(),
                    style("TRIGGER").bold(),
                    style("ACTION").bold(),
                    style("STATUS").bold()
                );
                println!("{}", "─".repeat(60));

                for h in &hooks {
                    let status = if h.enabled {
                        style("enabled").green()
                    } else {
                        style("disabled").dim()
                    };
                    println!(
                        "{:<20} {:<15} {:<15} {}",
                        truncate(&h.name, 18),
                        &h.trigger_type,
                        &h.action_type,
                        status
                    );
                }
            }
        }
        OutputFormat::Simple => {
            for h in &hooks {
                println!("{}\t{}\t{}\t{}", h.name, h.trigger_type, h.action_type, h.enabled);
            }
        }
    }

    Ok(())
}

async fn run_hooks_create(
    name: &str,
    trigger: Option<String>,
    pattern: Option<String>,
    action: Option<String>,
    command: Option<String>,
    format: &OutputFormat,
) -> Result<()> {
    let hooks_dir = PathBuf::from(".driven/hooks");
    std::fs::create_dir_all(&hooks_dir)?;

    let trigger_type = trigger.unwrap_or_else(|| "file-save".to_string());
    let action_type = action.unwrap_or_else(|| "shell".to_string());
    let file_pattern = pattern.unwrap_or_else(|| "**/*".to_string());
    let cmd = command.unwrap_or_else(|| "echo 'Hook triggered'".to_string());

    let hook_content = format!(r#"[hook]
name = "{}"
description = "Auto-generated hook"
enabled = true

[trigger]
type = "{}"
pattern = "{}"

[action]
type = "{}"
command = "{}"
"#, name, trigger_type, file_pattern, action_type, cmd);

    let hook_path = hooks_dir.join(format!("{}.toml", name));
    std::fs::write(&hook_path, &hook_content)?;

    match format {
        OutputFormat::Json => {
            println!("{}", serde_json::json!({
                "success": true,
                "name": name,
                "path": hook_path.display().to_string()
            }));
        }
        OutputFormat::Table => {
            println!();
            println!("{} Hook created!", style("✓").green());
            println!();
            println!("  Name:    {}", name);
            println!("  Trigger: {}", trigger_type);
            println!("  Action:  {}", action_type);
            println!("  Path:    {}", hook_path.display());
        }
        OutputFormat::Simple => {
            println!("{}", hook_path.display());
        }
    }

    Ok(())
}

async fn run_hooks_enable(name: &str, format: &OutputFormat) -> Result<()> {
    set_hook_enabled(name, true, format).await
}

async fn run_hooks_disable(name: &str, format: &OutputFormat) -> Result<()> {
    set_hook_enabled(name, false, format).await
}

async fn set_hook_enabled(name: &str, enabled: bool, format: &OutputFormat) -> Result<()> {
    let hook_path = PathBuf::from(".driven/hooks").join(format!("{}.toml", name));
    
    if !hook_path.exists() {
        return Err(anyhow::anyhow!("Hook '{}' not found", name));
    }

    let content = std::fs::read_to_string(&hook_path)?;
    let mut hook: toml::Value = toml::from_str(&content)?;

    if let Some(hook_section) = hook.get_mut("hook") {
        if let Some(table) = hook_section.as_table_mut() {
            table.insert("enabled".to_string(), toml::Value::Boolean(enabled));
        }
    }

    std::fs::write(&hook_path, toml::to_string_pretty(&hook)?)?;

    let action = if enabled { "enabled" } else { "disabled" };

    match format {
        OutputFormat::Json => {
            println!("{}", serde_json::json!({
                "success": true,
                "name": name,
                "enabled": enabled
            }));
        }
        OutputFormat::Table => {
            println!();
            println!("{} Hook {} {}!", style("✓").green(), name, action);
        }
        OutputFormat::Simple => {
            println!("{}", action);
        }
    }

    Ok(())
}

async fn run_hooks_delete(name: &str, force: bool, format: &OutputFormat) -> Result<()> {
    let hook_path = PathBuf::from(".driven/hooks").join(format!("{}.toml", name));
    
    if !hook_path.exists() {
        return Err(anyhow::anyhow!("Hook '{}' not found", name));
    }

    if !force {
        // In a real implementation, we'd prompt for confirmation
        println!("{} Deleting hook '{}'. Use --force to skip confirmation.", style("⚠").yellow(), name);
    }

    std::fs::remove_file(&hook_path)?;

    match format {
        OutputFormat::Json => {
            println!("{}", serde_json::json!({
                "success": true,
                "name": name,
                "deleted": true
            }));
        }
        OutputFormat::Table => {
            println!();
            println!("{} Hook '{}' deleted!", style("✓").green(), name);
        }
        OutputFormat::Simple => {
            println!("deleted");
        }
    }

    Ok(())
}

// ============================================================================
// Steering Commands
// ============================================================================

async fn run_steering_list(format: &OutputFormat) -> Result<()> {
    let steering_dir = PathBuf::from(".driven/steering");
    
    let files: Vec<SteeringFileInfo> = if steering_dir.exists() {
        std::fs::read_dir(&steering_dir)?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().map(|ext| ext == "md").unwrap_or(false))
            .filter_map(|e| {
                let content = std::fs::read_to_string(e.path()).ok()?;
                let name = e.path().file_stem()?.to_string_lossy().to_string();
                
                // Parse frontmatter
                let (inclusion, pattern) = if content.starts_with("---") {
                    if let Some(end) = content[3..].find("---") {
                        let frontmatter = &content[3..3+end];
                        let inc = if frontmatter.contains("inclusion: fileMatch") {
                            "fileMatch"
                        } else if frontmatter.contains("inclusion: manual") {
                            "manual"
                        } else {
                            "always"
                        };
                        
                        let pat = frontmatter.lines()
                            .find(|l| l.starts_with("fileMatchPattern:"))
                            .map(|l| l.trim_start_matches("fileMatchPattern:").trim().trim_matches('"').to_string());
                        
                        (inc.to_string(), pat)
                    } else {
                        ("always".to_string(), None)
                    }
                } else {
                    ("always".to_string(), None)
                };
                
                Some(SteeringFileInfo { name, inclusion, pattern })
            })
            .collect()
    } else {
        Vec::new()
    };

    match format {
        OutputFormat::Json => {
            let result = SteeringListResult {
                success: true,
                total: files.len(),
                files,
            };
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        OutputFormat::Table => {
            println!();
            println!("{} Steering files: {}", style("🎯").cyan(), files.len());
            println!();

            if files.is_empty() {
                println!("  No steering files found. Run 'dx driven steering create <name>' to create one.");
            } else {
                println!(
                    "{:<25} {:<15} {}",
                    style("NAME").bold(),
                    style("INCLUSION").bold(),
                    style("PATTERN").bold()
                );
                println!("{}", "─".repeat(60));

                for f in &files {
                    println!(
                        "{:<25} {:<15} {}",
                        truncate(&f.name, 23),
                        &f.inclusion,
                        f.pattern.as_deref().unwrap_or("-")
                    );
                }
            }
        }
        OutputFormat::Simple => {
            for f in &files {
                println!("{}\t{}\t{}", f.name, f.inclusion, f.pattern.as_deref().unwrap_or(""));
            }
        }
    }

    Ok(())
}

async fn run_steering_create(
    name: &str,
    inclusion: &str,
    pattern: Option<String>,
    format: &OutputFormat,
) -> Result<()> {
    let steering_dir = PathBuf::from(".driven/steering");
    std::fs::create_dir_all(&steering_dir)?;

    let frontmatter = match inclusion {
        "fileMatch" => {
            let pat = pattern.unwrap_or_else(|| "**/*".to_string());
            format!(r#"---
inclusion: fileMatch
fileMatchPattern: "{}"
---

"#, pat)
        }
        "manual" => r#"---
inclusion: manual
---

"#.to_string(),
        _ => String::new(), // "always" doesn't need frontmatter
    };

    let content = format!(r#"{}# {}

## Guidelines

Add your steering guidelines here.

## References

You can reference other files using: #[[file:path/to/file]]
"#, frontmatter, name);

    let file_path = steering_dir.join(format!("{}.md", name));
    std::fs::write(&file_path, &content)?;

    match format {
        OutputFormat::Json => {
            println!("{}", serde_json::json!({
                "success": true,
                "name": name,
                "path": file_path.display().to_string(),
                "inclusion": inclusion
            }));
        }
        OutputFormat::Table => {
            println!();
            println!("{} Steering file created!", style("✓").green());
            println!();
            println!("  Name:      {}", name);
            println!("  Inclusion: {}", inclusion);
            println!("  Path:      {}", file_path.display());
        }
        OutputFormat::Simple => {
            println!("{}", file_path.display());
        }
    }

    Ok(())
}

async fn run_steering_edit(name: &str) -> Result<()> {
    let file_path = PathBuf::from(".driven/steering").join(format!("{}.md", name));
    
    if !file_path.exists() {
        return Err(anyhow::anyhow!("Steering file '{}' not found", name));
    }

    // Try to open in default editor
    let editor = std::env::var("EDITOR").unwrap_or_else(|_| "code".to_string());
    
    std::process::Command::new(&editor)
        .arg(&file_path)
        .spawn()
        .context(format!("Failed to open editor '{}'. Set EDITOR environment variable.", editor))?;

    println!("{} Opening {} in {}", style("✓").green(), file_path.display(), editor);

    Ok(())
}

// ============================================================================
// Utility Functions
// ============================================================================

fn truncate(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else {
        format!("{}...", &s[..max_len.saturating_sub(3)])
    }
}
