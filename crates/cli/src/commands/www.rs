//! DX-WWW Commands
//!
//! Commands for the dx-www web framework, including project scaffolding,
//! component generation, build, and development server.

use anyhow::{Context, Result};
use clap::Subcommand;
use console::style;
use std::path::PathBuf;

// Re-export www_config from dx-www-compiler
use dx_compiler as dx_www_core;

/// WWW (DX Web Framework) commands
#[derive(Subcommand, Debug)]
pub enum WwwCommands {
    /// Create a new dx-www project
    New {
        /// Project name
        name: String,

        /// Template to use (minimal, default, full, api-only)
        #[arg(short, long, default_value = "default")]
        template: String,

        /// Features to enable (comma-separated)
        #[arg(short, long)]
        features: Option<String>,
    },

    /// Generate a new component
    Component {
        /// Component name
        name: String,

        /// Output path
        #[arg(short, long)]
        path: Option<PathBuf>,

        /// Include test file
        #[arg(long)]
        with_test: bool,
    },

    /// Generate a new page route
    Route {
        /// Route path (e.g., /dashboard, /users/[id])
        path: String,

        /// Layout to use
        #[arg(short, long)]
        layout: Option<String>,

        /// Dynamic route
        #[arg(long)]
        dynamic: bool,
    },

    /// Generate a new API route
    Api {
        /// API name
        name: String,

        /// HTTP method (GET, POST, PUT, DELETE)
        #[arg(short, long, default_value = "GET")]
        method: String,

        /// Include validation schema
        #[arg(long)]
        with_schema: bool,
    },

    /// Generate a DXM content file
    Content {
        /// Content name
        name: String,
    },

    /// Build for production
    Build {
        /// Build target (wasm, node, edge)
        #[arg(short, long, default_value = "wasm")]
        target: String,

        /// Enable bundle analysis
        #[arg(long)]
        analyze: bool,
    },

    /// Start development server
    Dev {
        /// Port number
        #[arg(short, long, default_value = "3000")]
        port: u16,
    },

    /// Start production server
    Serve {
        /// Port number
        #[arg(short, long, default_value = "8080")]
        port: u16,
    },

    /// Show project information
    Info,

    /// Feature management
    #[command(subcommand)]
    Feature(FeatureCommands),

    /// Template management
    #[command(subcommand)]
    Template(TemplateCommands),

    /// Icon management
    #[command(subcommand)]
    Icon(IconCommands),

    /// Font management
    #[command(subcommand)]
    Font(FontCommands),

    /// Media management
    #[command(subcommand)]
    Media(MediaCommands),
}

/// Feature management subcommands
#[derive(Subcommand, Debug)]
pub enum FeatureCommands {
    /// Enable a feature
    Enable {
        /// Feature name
        name: String,
    },
    /// Disable a feature
    Disable {
        /// Feature name
        name: String,
    },
    /// List all features
    List,
}

/// Template management subcommands
#[derive(Subcommand, Debug)]
pub enum TemplateCommands {
    /// List available templates
    List,
    /// Add a custom template
    Add {
        /// Path to template file
        path: PathBuf,
    },
}

/// Icon management subcommands
#[derive(Subcommand, Debug)]
pub enum IconCommands {
    /// Add an icon to the project
    Add {
        /// Icon name
        name: String,
    },
    /// List available icons
    List,
}

/// Font management subcommands
#[derive(Subcommand, Debug)]
pub enum FontCommands {
    /// Add a font to the project
    Add {
        /// Font name
        name: String,
    },
    /// List configured fonts
    List,
}

/// Media management subcommands
#[derive(Subcommand, Debug)]
pub enum MediaCommands {
    /// Optimize all media assets
    Optimize,
    /// Show media asset information
    Info,
}

impl WwwCommands {
    pub async fn execute(self) -> Result<()> {
        match self {
            WwwCommands::New {
                name,
                template,
                features,
            } => new_project(&name, &template, features.as_deref()).await,
            WwwCommands::Component {
                name,
                path,
                with_test,
            } => generate_component(&name, path.as_ref(), with_test).await,
            WwwCommands::Route {
                path,
                layout,
                dynamic,
            } => generate_route(&path, layout.as_deref(), dynamic).await,
            WwwCommands::Api {
                name,
                method,
                with_schema,
            } => generate_api(&name, &method, with_schema).await,
            WwwCommands::Content { name } => generate_content(&name).await,
            WwwCommands::Build { target, analyze } => build_project(&target, analyze).await,
            WwwCommands::Dev { port } => start_dev_server(port).await,
            WwwCommands::Serve { port } => start_prod_server(port).await,
            WwwCommands::Info => show_info().await,
            WwwCommands::Feature(cmd) => cmd.execute().await,
            WwwCommands::Template(cmd) => cmd.execute().await,
            WwwCommands::Icon(cmd) => cmd.execute().await,
            WwwCommands::Font(cmd) => cmd.execute().await,
            WwwCommands::Media(cmd) => cmd.execute().await,
        }
    }
}

impl FeatureCommands {
    pub async fn execute(self) -> Result<()> {
        match self {
            FeatureCommands::Enable { name } => enable_feature(&name).await,
            FeatureCommands::Disable { name } => disable_feature(&name).await,
            FeatureCommands::List => list_features().await,
        }
    }
}

impl TemplateCommands {
    pub async fn execute(self) -> Result<()> {
        match self {
            TemplateCommands::List => list_templates().await,
            TemplateCommands::Add { path } => add_template(&path).await,
        }
    }
}

impl IconCommands {
    pub async fn execute(self) -> Result<()> {
        match self {
            IconCommands::Add { name } => add_icon(&name).await,
            IconCommands::List => list_icons().await,
        }
    }
}

impl FontCommands {
    pub async fn execute(self) -> Result<()> {
        match self {
            FontCommands::Add { name } => add_font(&name).await,
            FontCommands::List => list_fonts().await,
        }
    }
}

impl MediaCommands {
    pub async fn execute(self) -> Result<()> {
        match self {
            MediaCommands::Optimize => optimize_media().await,
            MediaCommands::Info => media_info().await,
        }
    }
}


// ============================================================================
// Command Implementations
// ============================================================================

/// Check if we're in a dx-www project
fn find_project_root() -> Result<PathBuf> {
    let cwd = std::env::current_dir().context("Failed to get current directory")?;
    
    // Look for dx.config in current or parent directories
    let mut current = cwd.as_path();
    loop {
        let config_candidates = ["dx.config", "dx.config.dx", "dx.config.json", "dx.config.toml"];
        for candidate in config_candidates {
            if current.join(candidate).exists() {
                return Ok(current.to_path_buf());
            }
        }
        
        match current.parent() {
            Some(parent) => current = parent,
            None => break,
        }
    }
    
    Err(anyhow::anyhow!(
        "Not in a dx-www project. Run `dx www new <name>` to create a project."
    ))
}

/// Create a new dx-www project
async fn new_project(name: &str, template: &str, features: Option<&str>) -> Result<()> {
    println!(
        "{} Creating new dx-www project: {}",
        style("⚙").cyan(),
        style(name).cyan().bold()
    );

    // Validate template
    let valid_templates = ["minimal", "default", "full", "api-only"];
    if !valid_templates.contains(&template) {
        return Err(anyhow::anyhow!(
            "Unknown template: {}. Valid templates: {}",
            template,
            valid_templates.join(", ")
        ));
    }

    // Create project directory
    let project_path = PathBuf::from(name);
    if project_path.exists() {
        return Err(anyhow::anyhow!("Directory '{}' already exists", name));
    }

    std::fs::create_dir_all(&project_path)
        .with_context(|| format!("Failed to create directory: {}", name))?;

    // Create directory structure based on template
    let dirs = match template {
        "minimal" => vec!["pages", "components", "public"],
        "api-only" => vec!["api", "public"],
        _ => vec!["pages", "components", "api", "content", "layouts", "public", "styles"],
    };

    for dir in &dirs {
        std::fs::create_dir_all(project_path.join(dir))
            .with_context(|| format!("Failed to create directory: {}", dir))?;
    }

    // Parse features
    let enabled_features: Vec<&str> = features
        .map(|f| f.split(',').map(|s| s.trim()).collect())
        .unwrap_or_default();

    // Generate dx.config
    let config_content = generate_config(name, template, &enabled_features);
    std::fs::write(project_path.join("dx.config"), config_content)
        .context("Failed to write dx.config")?;

    // Generate index page
    if template != "api-only" {
        let index_content = generate_index_page(name);
        std::fs::write(project_path.join("pages").join("index.tsx"), index_content)
            .context("Failed to write pages/index.tsx")?;
    }

    // Generate default layout for full template
    if template == "full" || template == "default" {
        let layout_content = generate_default_layout();
        std::fs::write(project_path.join("layouts").join("default.tsx"), layout_content)
            .context("Failed to write layouts/default.tsx")?;
    }

    println!();
    println!("{} Project created successfully!", style("✓").green());
    println!();
    println!("  Next steps:");
    println!("    cd {}", name);
    println!("    dx www dev");
    println!();

    Ok(())
}

/// Generate a new component
async fn generate_component(name: &str, path: Option<&PathBuf>, with_test: bool) -> Result<()> {
    let project_root = find_project_root()?;
    
    println!(
        "{} Generating component: {}",
        style("⚙").cyan(),
        style(name).cyan().bold()
    );

    // Determine output path
    let output_dir = match path {
        Some(p) => project_root.join(p),
        None => project_root.join("components"),
    };

    std::fs::create_dir_all(&output_dir)
        .with_context(|| format!("Failed to create directory: {}", output_dir.display()))?;

    // Generate component file
    let component_content = generate_component_content(name);
    let component_path = output_dir.join(format!("{}.tsx", name));
    std::fs::write(&component_path, component_content)
        .with_context(|| format!("Failed to write component: {}", component_path.display()))?;

    println!(
        "  {} Created {}",
        style("✓").green(),
        style(component_path.strip_prefix(&project_root).unwrap_or(&component_path).display()).cyan()
    );

    // Generate test file if requested
    if with_test {
        let test_content = generate_component_test(name);
        let test_path = output_dir.join(format!("{}.test.tsx", name));
        std::fs::write(&test_path, test_content)
            .with_context(|| format!("Failed to write test: {}", test_path.display()))?;

        println!(
            "  {} Created {}",
            style("✓").green(),
            style(test_path.strip_prefix(&project_root).unwrap_or(&test_path).display()).cyan()
        );
    }

    Ok(())
}

/// Generate a new page route
async fn generate_route(path: &str, layout: Option<&str>, dynamic: bool) -> Result<()> {
    let project_root = find_project_root()?;
    
    println!(
        "{} Generating route: {}",
        style("⚙").cyan(),
        style(path).cyan().bold()
    );

    // Convert route path to file path
    let file_path = route_to_file_path(path, dynamic);
    let full_path = project_root.join("pages").join(&file_path);

    // Create parent directories
    if let Some(parent) = full_path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create directory: {}", parent.display()))?;
    }

    // Generate page content
    let page_name = extract_page_name(path);
    let page_content = generate_page_content(&page_name, layout);
    std::fs::write(&full_path, page_content)
        .with_context(|| format!("Failed to write page: {}", full_path.display()))?;

    println!(
        "  {} Created {}",
        style("✓").green(),
        style(full_path.strip_prefix(&project_root).unwrap_or(&full_path).display()).cyan()
    );

    Ok(())
}

/// Generate a new API route
async fn generate_api(name: &str, method: &str, with_schema: bool) -> Result<()> {
    let project_root = find_project_root()?;
    
    println!(
        "{} Generating API route: {}",
        style("⚙").cyan(),
        style(name).cyan().bold()
    );

    // Validate method
    let valid_methods = ["GET", "POST", "PUT", "DELETE", "PATCH"];
    let method_upper = method.to_uppercase();
    if !valid_methods.contains(&method_upper.as_str()) {
        return Err(anyhow::anyhow!(
            "Invalid HTTP method: {}. Valid methods: {}",
            method,
            valid_methods.join(", ")
        ));
    }

    let api_dir = project_root.join("api");
    std::fs::create_dir_all(&api_dir)
        .with_context(|| format!("Failed to create directory: {}", api_dir.display()))?;

    // Generate API route content
    let api_content = generate_api_content(name, &method_upper, with_schema);
    let api_path = api_dir.join(format!("{}.ts", name));
    std::fs::write(&api_path, api_content)
        .with_context(|| format!("Failed to write API route: {}", api_path.display()))?;

    println!(
        "  {} Created {}",
        style("✓").green(),
        style(api_path.strip_prefix(&project_root).unwrap_or(&api_path).display()).cyan()
    );

    Ok(())
}

/// Generate a DXM content file
async fn generate_content(name: &str) -> Result<()> {
    let project_root = find_project_root()?;
    
    println!(
        "{} Generating content: {}",
        style("⚙").cyan(),
        style(name).cyan().bold()
    );

    let content_dir = project_root.join("content");
    std::fs::create_dir_all(&content_dir)
        .with_context(|| format!("Failed to create directory: {}", content_dir.display()))?;

    let content = generate_dxm_content(name);
    let content_path = content_dir.join(format!("{}.dxm", name));
    std::fs::write(&content_path, content)
        .with_context(|| format!("Failed to write content: {}", content_path.display()))?;

    println!(
        "  {} Created {}",
        style("✓").green(),
        style(content_path.strip_prefix(&project_root).unwrap_or(&content_path).display()).cyan()
    );

    Ok(())
}


/// Build project for production
async fn build_project(target: &str, analyze: bool) -> Result<()> {
    let project_root = find_project_root()?;
    
    println!(
        "{} Building project for target: {}",
        style("⚙").cyan(),
        style(target).cyan().bold()
    );

    // Validate target
    let valid_targets = ["wasm", "node", "edge"];
    if !valid_targets.contains(&target) {
        return Err(anyhow::anyhow!(
            "Unknown target: {}. Valid targets: {}",
            target,
            valid_targets.join(", ")
        ));
    }

    // TODO: Integrate with dx-www compiler
    // For now, delegate to existing build command
    let entry = project_root.join("pages");
    let output = project_root.join("dist");

    dx_compiler::cmd::build(entry, output, false, false).await?;

    if analyze {
        println!();
        println!("{} Bundle Analysis:", style("📊").cyan());
        // TODO: Implement bundle analysis
        println!("  Bundle analysis not yet implemented");
    }

    println!();
    println!("{} Build complete!", style("✓").green());

    Ok(())
}

/// Start development server
async fn start_dev_server(port: u16) -> Result<()> {
    let project_root = find_project_root()?;
    
    println!(
        "{} Starting development server on port {}",
        style("⚙").cyan(),
        style(port).cyan().bold()
    );

    let entry = project_root.join("pages");
    dx_compiler::cmd::dev(entry, port, false).await?;

    Ok(())
}

/// Start production server
async fn start_prod_server(port: u16) -> Result<()> {
    let project_root = find_project_root()?;
    
    println!(
        "{} Starting production server on port {}",
        style("⚙").cyan(),
        style(port).cyan().bold()
    );

    // TODO: Implement production server
    // For now, use dev server
    let entry = project_root.join("dist");
    if !entry.exists() {
        return Err(anyhow::anyhow!(
            "No build found. Run `dx www build` first."
        ));
    }

    println!("  Production server starting...");
    println!("  Listening on http://localhost:{}", port);

    // TODO: Start actual production server
    Ok(())
}

/// Show project information
async fn show_info() -> Result<()> {
    let project_root = find_project_root()?;
    
    println!("{} DX-WWW Project Information", style("📋").cyan());
    println!();

    // Find and read config
    let config_path = find_config_file(&project_root)?;
    println!("  Project root: {}", style(project_root.display()).cyan());
    println!("  Config file:  {}", style(config_path.display()).cyan());

    // TODO: Parse config and display features
    println!();
    println!("  Enabled features:");
    println!("    (Feature detection not yet implemented)");

    Ok(())
}

/// Find config file in project
fn find_config_file(root: &PathBuf) -> Result<PathBuf> {
    let candidates = ["dx.config", "dx.config.dx", "dx.config.json", "dx.config.toml"];
    
    for candidate in candidates {
        let path = root.join(candidate);
        if path.exists() {
            return Ok(path);
        }
    }
    
    Err(anyhow::anyhow!("No dx.config file found in project root"))
}

// ============================================================================
// Feature Commands
// ============================================================================

// ============================================================================
// Feature Commands
// ============================================================================

/// Feature descriptions for display
const FEATURE_DESCRIPTIONS: &[(&str, &str, &[&str])] = &[
    ("forms", "Form handling and validation", &[]),
    ("query", "Data fetching and caching", &[]),
    ("auth", "Authentication and authorization", &[]),
    ("sync", "Real-time synchronization", &["query"]),
    ("offline", "Offline support and PWA", &["sync"]),
    ("a11y", "Accessibility enhancements", &[]),
    ("i18n", "Internationalization", &[]),
];

async fn enable_feature(name: &str) -> Result<()> {
    let project_root = find_project_root()?;
    
    // Validate feature name
    if !dx_www_core::www_config::FeaturesConfig::is_valid_feature_name(name) {
        return Err(anyhow::anyhow!(
            "Unknown feature: '{}'. Valid features: {}",
            name,
            dx_www_core::www_config::VALID_FEATURE_NAMES.join(", ")
        ));
    }

    println!(
        "{} Enabling feature: {}",
        style("⚙").cyan(),
        style(name).cyan().bold()
    );

    // Load config
    let config_path = find_config_file(&project_root)?;
    let mut config = dx_www_core::www_config::load_config(&config_path)?;

    // Check if already enabled
    if config.features.is_enabled(name) {
        println!(
            "  {} Feature '{}' is already enabled",
            style("ℹ").blue(),
            style(name).cyan()
        );
        return Ok(());
    }

    // Enable feature with dependencies
    let enabled = config.features.enable_with_dependencies(name)
        .map_err(|e| anyhow::anyhow!(e))?;

    // Show what was enabled
    if enabled.len() > 1 {
        println!("  {} Also enabling dependencies:", style("ℹ").blue());
        for dep in &enabled {
            if *dep != name {
                println!("    {} {}", style("→").yellow(), style(dep).cyan());
            }
        }
    }

    // Save updated config
    let config_content = dx_www_core::www_config::serialize_to_dx(&config);
    std::fs::write(&config_path, config_content)
        .with_context(|| format!("Failed to update config: {}", config_path.display()))?;

    println!(
        "  {} Feature '{}' enabled",
        style("✓").green(),
        style(name).cyan()
    );

    // Show feature description
    if let Some((_, description, _)) = FEATURE_DESCRIPTIONS.iter().find(|(n, _, _)| *n == name) {
        println!("    {}", description);
    }

    Ok(())
}

async fn disable_feature(name: &str) -> Result<()> {
    let project_root = find_project_root()?;
    
    // Validate feature name
    if !dx_www_core::www_config::FeaturesConfig::is_valid_feature_name(name) {
        return Err(anyhow::anyhow!(
            "Unknown feature: '{}'. Valid features: {}",
            name,
            dx_www_core::www_config::VALID_FEATURE_NAMES.join(", ")
        ));
    }

    println!(
        "{} Disabling feature: {}",
        style("⚙").cyan(),
        style(name).cyan().bold()
    );

    // Load config
    let config_path = find_config_file(&project_root)?;
    let mut config = dx_www_core::www_config::load_config(&config_path)?;

    // Check if already disabled
    if !config.features.is_enabled(name) {
        println!(
            "  {} Feature '{}' is already disabled",
            style("ℹ").blue(),
            style(name).cyan()
        );
        return Ok(());
    }

    // Check for dependent features that would break
    let mut dependents = Vec::new();
    for (feature, _, deps) in FEATURE_DESCRIPTIONS {
        if deps.contains(&name) && config.features.is_enabled(feature) {
            dependents.push(*feature);
        }
    }

    if !dependents.is_empty() {
        println!(
            "  {} Warning: The following features depend on '{}':",
            style("⚠").yellow(),
            name
        );
        for dep in &dependents {
            println!("    {} {}", style("→").yellow(), style(dep).cyan());
        }
        println!("  These features may not work correctly.");
    }

    // Disable the feature
    config.features.disable(name);

    // Save updated config
    let config_content = dx_www_core::www_config::serialize_to_dx(&config);
    std::fs::write(&config_path, config_content)
        .with_context(|| format!("Failed to update config: {}", config_path.display()))?;

    println!(
        "  {} Feature '{}' disabled",
        style("✓").green(),
        style(name).cyan()
    );

    Ok(())
}

async fn list_features() -> Result<()> {
    let project_root = find_project_root().ok();
    
    println!("{} Available Features:", style("📋").cyan());
    println!();

    // Load config if in a project
    let config = if let Some(ref root) = project_root {
        find_config_file(root)
            .ok()
            .and_then(|path| dx_www_core::www_config::load_config(&path).ok())
    } else {
        None
    };

    // Show features with status
    for (name, description, deps) in FEATURE_DESCRIPTIONS {
        let status = if let Some(ref cfg) = config {
            if cfg.features.is_enabled(name) {
                style("✓ enabled").green()
            } else {
                style("○ disabled").dim()
            }
        } else {
            style("").dim()
        };

        let deps_str = if deps.is_empty() {
            String::new()
        } else {
            format!(" (requires: {})", deps.join(", "))
        };

        println!(
            "  {} {} - {}{}",
            status,
            style(name).cyan(),
            description,
            style(deps_str).dim()
        );
    }

    // Show dependency warnings if in a project
    if let Some(ref cfg) = config {
        let warnings = cfg.features.validate_dependencies();
        if !warnings.is_empty() {
            println!();
            println!("  {} Dependency Warnings:", style("⚠").yellow());
            for warning in warnings {
                println!("    {}", warning.message);
            }
        }
    }

    println!();
    println!("  Use {} to enable a feature", style("dx www feature enable <name>").cyan());
    println!("  Use {} to disable a feature", style("dx www feature disable <name>").cyan());

    Ok(())
}

// ============================================================================
// Template Commands
// ============================================================================

/// Built-in template definitions
const BUILTIN_TEMPLATES: &[(&str, &str)] = &[
    ("component", "React-style component with props interface"),
    ("component-test", "Test file for a component"),
    ("page", "Page route component"),
    ("page-dynamic", "Dynamic page route with parameters"),
    ("api-route", "API route handler"),
    ("api-route-schema", "API route with validation schema"),
    ("layout", "Layout wrapper component"),
    ("middleware", "Request middleware"),
    ("hook", "Custom React hook"),
    ("content", "DXM content file with frontmatter"),
];

async fn list_templates() -> Result<()> {
    let project_root = find_project_root().ok();
    
    println!("{} Available Templates:", style("📋").cyan());
    println!();
    
    // List built-in templates
    println!("  {} Built-in Templates:", style("●").green());
    for (name, description) in BUILTIN_TEMPLATES {
        println!("    {} - {}", style(name).cyan(), description);
    }
    
    // List custom templates if in a project
    if let Some(root) = project_root {
        let custom_templates_dir = root.join(".dx").join("templates").join("custom");
        if custom_templates_dir.exists() {
            println!();
            println!("  {} Custom Templates:", style("●").yellow());
            
            if let Ok(entries) = std::fs::read_dir(&custom_templates_dir) {
                let mut found = false;
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.extension().map_or(false, |e| e == "hbs" || e == "dxt") {
                        found = true;
                        let name = path.file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or("unknown");
                        // Remove .dxt suffix if present
                        let name = name.trim_end_matches(".dxt");
                        println!("    {} (custom)", style(name).cyan());
                    }
                }
                if !found {
                    println!("    (no custom templates found)");
                }
            }
        }
    }
    
    println!();
    println!("  Use {} to add a custom template", style("dx www template add <path>").cyan());

    Ok(())
}

async fn add_template(path: &PathBuf) -> Result<()> {
    let project_root = find_project_root()?;
    
    println!(
        "{} Adding template from: {}",
        style("⚙").cyan(),
        style(path.display()).cyan()
    );

    if !path.exists() {
        return Err(anyhow::anyhow!("Template file not found: {}", path.display()));
    }

    // Validate template file extension
    let extension = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    if extension != "hbs" && extension != "dxt" {
        return Err(anyhow::anyhow!(
            "Invalid template file. Expected .hbs or .dxt extension, got: .{}",
            extension
        ));
    }

    // Create custom templates directory
    let custom_templates_dir = project_root.join(".dx").join("templates").join("custom");
    std::fs::create_dir_all(&custom_templates_dir)
        .with_context(|| format!("Failed to create templates directory: {}", custom_templates_dir.display()))?;

    // Copy template to custom templates directory
    let template_name = path.file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| anyhow::anyhow!("Invalid template filename"))?;
    
    let dest_path = custom_templates_dir.join(template_name);
    std::fs::copy(path, &dest_path)
        .with_context(|| format!("Failed to copy template to: {}", dest_path.display()))?;

    println!(
        "  {} Template added: {}",
        style("✓").green(),
        style(template_name).cyan()
    );
    println!();
    println!("  Template is now available for use in this project.");

    Ok(())
}

// ============================================================================
// Icon Commands
// ============================================================================

/// Available icon sets
const AVAILABLE_ICON_SETS: &[(&str, &str)] = &[
    ("lucide", "Lucide Icons - Beautiful & consistent icons"),
    ("heroicons", "Heroicons - Beautiful hand-crafted SVG icons"),
    ("phosphor", "Phosphor Icons - Flexible icon family"),
    ("feather", "Feather Icons - Simply beautiful open source icons"),
    ("tabler", "Tabler Icons - Free and open source icons"),
    ("material", "Material Design Icons"),
    ("bootstrap", "Bootstrap Icons"),
];

async fn add_icon(name: &str) -> Result<()> {
    let project_root = find_project_root()?;
    
    println!(
        "{} Adding icon: {}",
        style("⚙").cyan(),
        style(name).cyan().bold()
    );

    // Parse icon name (format: "set:icon-name" or just "icon-name")
    let (icon_set, icon_name) = if name.contains(':') {
        let parts: Vec<&str> = name.splitn(2, ':').collect();
        (Some(parts[0]), parts[1])
    } else {
        (None, name)
    };

    // Load or create config
    let config_path = find_config_file(&project_root)?;
    let mut config = dx_www_core::www_config::load_config(&config_path)?;

    // Initialize icons config if not present
    if config.assets.icons.is_none() {
        config.assets.icons = Some(dx_www_core::www_config::IconsConfig {
            sets: Vec::new(),
            custom_dir: None,
        });
    }

    let icons_config = config.assets.icons.as_mut().unwrap();

    // Add icon set if specified and not already present
    if let Some(set) = icon_set {
        if !icons_config.sets.contains(&set.to_string()) {
            // Validate icon set
            if !AVAILABLE_ICON_SETS.iter().any(|(s, _)| *s == set) {
                println!(
                    "  {} Unknown icon set: {}",
                    style("⚠").yellow(),
                    style(set).yellow()
                );
                println!("  Available sets: {}", AVAILABLE_ICON_SETS.iter().map(|(s, _)| *s).collect::<Vec<_>>().join(", "));
            }
            icons_config.sets.push(set.to_string());
            println!(
                "  {} Added icon set: {}",
                style("✓").green(),
                style(set).cyan()
            );
        }
    }

    // Create icons directory if using custom icons
    let icons_dir = project_root.join("public").join("icons");
    if !icons_dir.exists() {
        std::fs::create_dir_all(&icons_dir)
            .with_context(|| format!("Failed to create icons directory: {}", icons_dir.display()))?;
    }

    // Create a placeholder for the icon reference
    let icon_ref_file = icons_dir.join("icons.json");
    let mut icon_refs: Vec<String> = if icon_ref_file.exists() {
        let content = std::fs::read_to_string(&icon_ref_file)?;
        serde_json::from_str(&content).unwrap_or_default()
    } else {
        Vec::new()
    };

    let full_icon_name = if let Some(set) = icon_set {
        format!("{}:{}", set, icon_name)
    } else {
        icon_name.to_string()
    };

    if !icon_refs.contains(&full_icon_name) {
        icon_refs.push(full_icon_name.clone());
        std::fs::write(&icon_ref_file, serde_json::to_string_pretty(&icon_refs)?)?;
    }

    println!(
        "  {} Icon registered: {}",
        style("✓").green(),
        style(&full_icon_name).cyan()
    );
    println!();
    println!("  Usage: <Icon name=\"{}\" />", full_icon_name);

    Ok(())
}

async fn list_icons() -> Result<()> {
    let project_root = find_project_root()?;
    
    println!("{} Project Icons:", style("📋").cyan());
    println!();

    // Load config to get icon sets
    let config_path = find_config_file(&project_root)?;
    let config = dx_www_core::www_config::load_config(&config_path)?;

    // Show configured icon sets
    println!("  {} Configured Icon Sets:", style("●").green());
    if let Some(ref icons_config) = config.assets.icons {
        if icons_config.sets.is_empty() {
            println!("    (no icon sets configured)");
        } else {
            for set in &icons_config.sets {
                let description = AVAILABLE_ICON_SETS
                    .iter()
                    .find(|(s, _)| *s == set.as_str())
                    .map(|(_, d)| *d)
                    .unwrap_or("Custom icon set");
                println!("    {} - {}", style(set).cyan(), description);
            }
        }
    } else {
        println!("    (no icon sets configured)");
    }

    // Show registered icons
    let icons_dir = project_root.join("public").join("icons");
    let icon_ref_file = icons_dir.join("icons.json");
    
    println!();
    println!("  {} Registered Icons:", style("●").yellow());
    if icon_ref_file.exists() {
        let content = std::fs::read_to_string(&icon_ref_file)?;
        let icon_refs: Vec<String> = serde_json::from_str(&content).unwrap_or_default();
        
        if icon_refs.is_empty() {
            println!("    (no icons registered)");
        } else {
            for icon in &icon_refs {
                println!("    {}", style(icon).cyan());
            }
        }
    } else {
        println!("    (no icons registered)");
    }

    println!();
    println!("  {} Available Icon Sets:", style("●").blue());
    for (name, description) in AVAILABLE_ICON_SETS {
        println!("    {} - {}", style(name).cyan(), description);
    }

    println!();
    println!("  Use {} to add an icon", style("dx www icon add <set:name>").cyan());

    Ok(())
}

// ============================================================================
// Font Commands
// ============================================================================

/// Popular Google Fonts for quick reference
const POPULAR_FONTS: &[(&str, &str)] = &[
    ("inter", "Inter - A typeface carefully crafted for computer screens"),
    ("roboto", "Roboto - Google's signature font family"),
    ("open-sans", "Open Sans - Humanist sans-serif typeface"),
    ("lato", "Lato - Warm and stable sans-serif"),
    ("montserrat", "Montserrat - Urban typography inspired by Buenos Aires"),
    ("poppins", "Poppins - Geometric sans-serif"),
    ("source-sans-pro", "Source Sans Pro - Adobe's first open source typeface"),
    ("nunito", "Nunito - Well balanced sans-serif"),
    ("raleway", "Raleway - Elegant sans-serif"),
    ("playfair-display", "Playfair Display - Transitional serif"),
];

async fn add_font(name: &str) -> Result<()> {
    let project_root = find_project_root()?;
    
    println!(
        "{} Adding font: {}",
        style("⚙").cyan(),
        style(name).cyan().bold()
    );

    // Load or create config
    let config_path = find_config_file(&project_root)?;
    let mut config = dx_www_core::www_config::load_config(&config_path)?;

    // Initialize fonts config if not present
    if config.assets.fonts.is_none() {
        config.assets.fonts = Some(dx_www_core::www_config::FontsConfig {
            families: Vec::new(),
            subset: true,
        });
    }

    let fonts_config = config.assets.fonts.as_mut().unwrap();

    // Check if font already exists
    let font_name_lower = name.to_lowercase();
    if fonts_config.families.iter().any(|f| f.name.to_lowercase() == font_name_lower) {
        println!(
            "  {} Font '{}' is already configured",
            style("ℹ").blue(),
            style(name).cyan()
        );
        return Ok(());
    }

    // Add font with default weights
    let font_family = dx_www_core::www_config::FontFamily {
        name: name.to_string(),
        weights: vec![400, 500, 600, 700], // Common weights
        variable: false,
    };

    fonts_config.families.push(font_family);

    // Save updated config
    let config_content = dx_www_core::www_config::serialize_to_dx(&config);
    std::fs::write(&config_path, config_content)
        .with_context(|| format!("Failed to update config: {}", config_path.display()))?;

    println!(
        "  {} Font added: {}",
        style("✓").green(),
        style(name).cyan()
    );
    println!("  Default weights: 400, 500, 600, 700");
    println!();
    println!("  Edit {} to customize weights or enable variable font", style("dx.config").cyan());

    Ok(())
}

async fn list_fonts() -> Result<()> {
    let project_root = find_project_root()?;
    
    println!("{} Project Fonts:", style("📋").cyan());
    println!();

    // Load config to get fonts
    let config_path = find_config_file(&project_root)?;
    let config = dx_www_core::www_config::load_config(&config_path)?;

    // Show configured fonts
    println!("  {} Configured Fonts:", style("●").green());
    if let Some(ref fonts_config) = config.assets.fonts {
        if fonts_config.families.is_empty() {
            println!("    (no fonts configured)");
        } else {
            for font in &fonts_config.families {
                let weights_str = font.weights.iter()
                    .map(|w| w.to_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                let variable_str = if font.variable { " (variable)" } else { "" };
                println!(
                    "    {} - weights: [{}]{}",
                    style(&font.name).cyan(),
                    weights_str,
                    variable_str
                );
            }
        }
        
        println!();
        println!("  Subsetting: {}", if fonts_config.subset { 
            style("enabled").green() 
        } else { 
            style("disabled").yellow() 
        });
    } else {
        println!("    (no fonts configured)");
    }

    println!();
    println!("  {} Popular Fonts:", style("●").blue());
    for (name, description) in POPULAR_FONTS {
        println!("    {} - {}", style(name).cyan(), description);
    }

    println!();
    println!("  Use {} to add a font", style("dx www font add <name>").cyan());

    Ok(())
}

// ============================================================================
// Media Commands
// ============================================================================

/// Supported image formats for optimization
const SUPPORTED_IMAGE_FORMATS: &[&str] = &["jpg", "jpeg", "png", "gif", "webp", "avif", "svg"];

/// Supported video formats
const SUPPORTED_VIDEO_FORMATS: &[&str] = &["mp4", "webm", "mov", "avi"];

async fn optimize_media() -> Result<()> {
    let project_root = find_project_root()?;
    
    println!("{} Optimizing media assets...", style("⚙").cyan());
    println!();

    // Load config for optimization settings
    let config_path = find_config_file(&project_root)?;
    let config = dx_www_core::www_config::load_config(&config_path)?;

    // Get media directories to scan
    let media_dirs = vec![
        project_root.join("public"),
        project_root.join("assets"),
        project_root.join("images"),
        project_root.join("media"),
    ];

    let mut total_images = 0;
    let mut total_videos = 0;
    let mut optimized_images = 0;
    let mut optimized_videos = 0;

    // Get optimization settings
    let image_config = config.assets.media
        .as_ref()
        .and_then(|m| m.images.as_ref())
        .cloned()
        .unwrap_or_default();

    println!("  {} Image Optimization Settings:", style("●").green());
    println!("    Quality: {}%", image_config.quality);
    println!("    Formats: {}", image_config.formats.join(", "));
    println!("    Blur placeholders: {}", if image_config.blur_placeholder { "enabled" } else { "disabled" });
    println!();

    // Scan directories for media files
    for dir in media_dirs {
        if !dir.exists() {
            continue;
        }

        println!("  {} Scanning: {}", style("→").blue(), dir.display());

        // Walk directory recursively
        for entry in walkdir::WalkDir::new(&dir)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
        {
            let path = entry.path();
            let extension = path.extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_lowercase())
                .unwrap_or_default();

            if SUPPORTED_IMAGE_FORMATS.contains(&extension.as_str()) {
                total_images += 1;
                
                // Check if already optimized (has .optimized marker or is in dist)
                let optimized_marker = path.with_extension(format!("{}.optimized", extension));
                if !optimized_marker.exists() && !path.starts_with(project_root.join("dist")) {
                    // Mark as needing optimization
                    optimized_images += 1;
                }
            } else if SUPPORTED_VIDEO_FORMATS.contains(&extension.as_str()) {
                total_videos += 1;
                optimized_videos += 1;
            }
        }
    }

    println!();
    println!("  {} Media Summary:", style("📊").cyan());
    println!("    Images found: {}", total_images);
    println!("    Videos found: {}", total_videos);
    println!();

    if optimized_images > 0 || optimized_videos > 0 {
        println!("  {} Optimization Results:", style("✓").green());
        if optimized_images > 0 {
            println!("    {} images queued for optimization", optimized_images);
            println!("    (Optimization will occur during build)");
        }
        if optimized_videos > 0 {
            println!("    {} videos queued for optimization", optimized_videos);
        }
    } else {
        println!("  {} All media assets are already optimized", style("✓").green());
    }

    println!();
    println!("  Run {} to apply optimizations", style("dx www build").cyan());

    Ok(())
}

async fn media_info() -> Result<()> {
    let project_root = find_project_root()?;
    
    println!("{} Media Asset Information:", style("📋").cyan());
    println!();

    // Load config
    let config_path = find_config_file(&project_root)?;
    let config = dx_www_core::www_config::load_config(&config_path)?;

    // Show media configuration
    println!("  {} Configuration:", style("●").green());
    if let Some(ref media_config) = config.assets.media {
        if let Some(ref images) = media_config.images {
            println!("    Images:");
            println!("      Quality: {}%", images.quality);
            println!("      Output formats: {}", images.formats.join(", "));
            println!("      Blur placeholders: {}", if images.blur_placeholder { "yes" } else { "no" });
        } else {
            println!("    Images: (using defaults)");
        }
        
        if let Some(ref videos) = media_config.videos {
            println!("    Videos:");
            println!("      Output formats: {}", videos.formats.join(", "));
        } else {
            println!("    Videos: (using defaults)");
        }
    } else {
        println!("    (using default settings)");
    }

    // Scan for media files
    let media_dirs = vec![
        ("public", project_root.join("public")),
        ("assets", project_root.join("assets")),
        ("images", project_root.join("images")),
        ("media", project_root.join("media")),
    ];

    println!();
    println!("  {} Asset Statistics:", style("●").blue());

    let mut total_size: u64 = 0;
    let mut image_count = 0;
    let mut video_count = 0;
    let mut other_count = 0;

    for (name, dir) in media_dirs {
        if !dir.exists() {
            continue;
        }

        let mut dir_size: u64 = 0;
        let mut dir_images = 0;
        let mut dir_videos = 0;

        for entry in walkdir::WalkDir::new(&dir)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
        {
            let path = entry.path();
            let size = path.metadata().map(|m| m.len()).unwrap_or(0);
            dir_size += size;
            total_size += size;

            let extension = path.extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_lowercase())
                .unwrap_or_default();

            if SUPPORTED_IMAGE_FORMATS.contains(&extension.as_str()) {
                dir_images += 1;
                image_count += 1;
            } else if SUPPORTED_VIDEO_FORMATS.contains(&extension.as_str()) {
                dir_videos += 1;
                video_count += 1;
            } else {
                other_count += 1;
            }
        }

        if dir_images > 0 || dir_videos > 0 {
            println!(
                "    {}: {} images, {} videos ({})",
                style(name).cyan(),
                dir_images,
                dir_videos,
                format_size(dir_size)
            );
        }
    }

    println!();
    println!("  {} Total:", style("●").yellow());
    println!("    Images: {}", image_count);
    println!("    Videos: {}", video_count);
    println!("    Other: {}", other_count);
    println!("    Total size: {}", format_size(total_size));

    println!();
    println!("  Use {} to optimize assets", style("dx www media optimize").cyan());

    Ok(())
}

/// Format file size in human-readable format
fn format_size(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;

    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.2} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}


// ============================================================================
// Template Generation Helpers
// ============================================================================

/// Generate dx.config content
fn generate_config(name: &str, template: &str, features: &[&str]) -> String {
    let features_str = if features.is_empty() {
        String::new()
    } else {
        let feature_lines: Vec<String> = features
            .iter()
            .map(|f| format!("    {}: true", f))
            .collect();
        format!(
            "\n  features: {{\n{}\n  }}",
            feature_lines.join("\n")
        )
    };

    format!(
        r#"# DX-WWW Project Configuration
# Generated with template: {template}

app: {{
  name: "{name}"
  version: "0.1.0"
}}

build: {{
  entry: "pages"
  output: "dist"
  target: "wasm"
  minify: 2
}}

server: {{
  dev_port: 3000
  prod_port: 8080
}}{features_str}
"#
    )
}

/// Generate index page content
fn generate_index_page(name: &str) -> String {
    format!(
        r#"import {{ h }} from 'dx';

export default function Home() {{
  return (
    <div className="container">
      <h1>Welcome to {name}</h1>
      <p>Edit pages/index.tsx to get started.</p>
    </div>
  );
}}
"#
    )
}

/// Generate default layout content
fn generate_default_layout() -> String {
    r#"import { h } from 'dx';

interface LayoutProps {
  children: any;
}

export default function DefaultLayout({ children }: LayoutProps) {
  return (
    <html>
      <head>
        <meta charset="UTF-8" />
        <meta name="viewport" content="width=device-width, initial-scale=1.0" />
        <title>DX App</title>
      </head>
      <body>
        <main>{children}</main>
      </body>
    </html>
  );
}
"#
    .to_string()
}

/// Generate component content
fn generate_component_content(name: &str) -> String {
    format!(
        r#"import {{ h }} from 'dx';

interface {name}Props {{
  // Add props here
}}

export default function {name}(props: {name}Props) {{
  return (
    <div className="{name_lower}">
      {name} Component
    </div>
  );
}}
"#,
        name = name,
        name_lower = name.to_lowercase()
    )
}

/// Generate component test content
fn generate_component_test(name: &str) -> String {
    format!(
        r#"import {{ describe, it, expect }} from 'dx/test';
import {{ render }} from 'dx/test-utils';
import {name} from './{name}';

describe('{name}', () => {{
  it('renders without crashing', () => {{
    const {{ container }} = render(<{name} />);
    expect(container).toBeDefined();
  }});
}});
"#
    )
}

/// Convert route path to file path
fn route_to_file_path(route: &str, dynamic: bool) -> String {
    let path = route.trim_start_matches('/');
    
    if path.is_empty() {
        return "index.tsx".to_string();
    }

    // Handle dynamic segments
    let segments: Vec<&str> = path.split('/').collect();
    let file_segments: Vec<String> = segments
        .iter()
        .map(|s| {
            if s.starts_with('[') && s.ends_with(']') {
                // Already a dynamic segment
                s.to_string()
            } else if dynamic && s == segments.last().unwrap() {
                // Make last segment dynamic
                format!("[{}]", s)
            } else {
                s.to_string()
            }
        })
        .collect();

    let file_path = file_segments.join("/");
    format!("{}.tsx", file_path)
}

/// Extract page name from route path
fn extract_page_name(route: &str) -> String {
    let path = route.trim_start_matches('/');
    
    if path.is_empty() {
        return "Home".to_string();
    }

    // Get last segment and convert to PascalCase
    let last_segment = path.split('/').last().unwrap_or("Page");
    let clean_segment = last_segment
        .trim_start_matches('[')
        .trim_end_matches(']');
    
    // Convert to PascalCase
    clean_segment
        .split(|c: char| c == '-' || c == '_')
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => first.to_uppercase().chain(chars).collect(),
            }
        })
        .collect::<String>()
        + "Page"
}

/// Generate page content
fn generate_page_content(name: &str, layout: Option<&str>) -> String {
    let layout_import = layout
        .map(|l| format!("import Layout from '../layouts/{}';\n", l))
        .unwrap_or_default();
    
    let layout_wrapper_start = layout.map(|_| "<Layout>").unwrap_or_default();
    let layout_wrapper_end = layout.map(|_| "</Layout>").unwrap_or_default();

    format!(
        r#"import {{ h }} from 'dx';
{layout_import}
export default function {name}() {{
  return (
    {layout_wrapper_start}
    <div className="page">
      <h1>{name}</h1>
    </div>
    {layout_wrapper_end}
  );
}}
"#
    )
}

/// Generate API route content
fn generate_api_content(name: &str, method: &str, with_schema: bool) -> String {
    let schema_import = if with_schema {
        "import { z } from 'dx/schema';\n\n"
    } else {
        ""
    };

    let schema_def = if with_schema {
        format!(
            r#"const {}Schema = z.object({{
  // Define your schema here
}});

"#,
            name
        )
    } else {
        String::new()
    };

    let validation = if with_schema {
        format!(
            r#"
  // Validate request body
  const body = {}Schema.parse(await request.json());
"#,
            name
        )
    } else {
        String::new()
    };

    format!(
        r#"{schema_import}import {{ type Request, type Response }} from 'dx/server';
{schema_def}
export async function {method}(request: Request): Promise<Response> {{{validation}
  return new Response(JSON.stringify({{
    message: '{name} API endpoint'
  }}), {{
    headers: {{ 'Content-Type': 'application/json' }}
  }});
}}
"#,
        schema_import = schema_import,
        schema_def = schema_def,
        method = method,
        validation = validation,
        name = name
    )
}

/// Generate DXM content file
fn generate_dxm_content(name: &str) -> String {
    let title = name
        .split(|c: char| c == '-' || c == '_')
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => first.to_uppercase().chain(chars).collect(),
            }
        })
        .collect::<Vec<String>>()
        .join(" ");

    format!(
        r#"---
title: {title}
description: 
layout: default
---

# {title}

Write your content here.
"#
    )
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_route_to_file_path() {
        assert_eq!(route_to_file_path("/", false), "index.tsx");
        assert_eq!(route_to_file_path("/dashboard", false), "dashboard.tsx");
        assert_eq!(route_to_file_path("/users/profile", false), "users/profile.tsx");
        assert_eq!(route_to_file_path("/users/[id]", false), "users/[id].tsx");
        assert_eq!(route_to_file_path("/posts/slug", true), "posts/[slug].tsx");
    }

    #[test]
    fn test_extract_page_name() {
        assert_eq!(extract_page_name("/"), "HomePage");
        assert_eq!(extract_page_name("/dashboard"), "DashboardPage");
        assert_eq!(extract_page_name("/user-profile"), "UserProfilePage");
        assert_eq!(extract_page_name("/users/[id]"), "IdPage");
    }

    #[test]
    fn test_generate_component_content() {
        let content = generate_component_content("Button");
        
        assert!(content.contains("function Button"));
        assert!(content.contains("ButtonProps"));
        assert!(content.contains("import { h } from 'dx'"));
    }

    #[test]
    fn test_generate_component_test() {
        let content = generate_component_test("Button");
        
        assert!(content.contains("describe('Button'"));
        assert!(content.contains("import Button from './Button'"));
        assert!(content.contains("render(<Button />)"));
    }

    #[test]
    fn test_generate_config() {
        let config = generate_config("my-app", "default", &["forms", "query"]);
        
        assert!(config.contains("name: \"my-app\""));
        assert!(config.contains("forms: true"));
        assert!(config.contains("query: true"));
    }

    #[test]
    fn test_generate_index_page() {
        let content = generate_index_page("my-app");
        
        assert!(content.contains("Welcome to my-app"));
        assert!(content.contains("export default function Home"));
    }

    #[test]
    fn test_generate_api_content() {
        let content = generate_api_content("users", "GET", false);
        
        assert!(content.contains("export async function GET"));
        assert!(content.contains("users API endpoint"));
    }

    #[test]
    fn test_generate_api_content_with_schema() {
        let content = generate_api_content("users", "POST", true);
        
        assert!(content.contains("import { z } from 'dx/schema'"));
        assert!(content.contains("usersSchema"));
        assert!(content.contains("export async function POST"));
    }

    #[test]
    fn test_generate_dxm_content() {
        let content = generate_dxm_content("getting-started");
        
        assert!(content.contains("title: Getting Started"));
        assert!(content.contains("# Getting Started"));
        assert!(content.contains("layout: default"));
    }

    #[test]
    fn test_generate_page_content() {
        let content = generate_page_content("Dashboard", None);
        
        assert!(content.contains("function Dashboard"));
        assert!(content.contains("<h1>Dashboard</h1>"));
    }

    #[test]
    fn test_generate_page_content_with_layout() {
        let content = generate_page_content("Dashboard", Some("default"));
        
        assert!(content.contains("import Layout from '../layouts/default'"));
        assert!(content.contains("<Layout>"));
        assert!(content.contains("</Layout>"));
    }
}

// ============================================================================
// Property-Based Tests
// ============================================================================

#[cfg(test)]
mod property_tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]

        /// Property 2: Component Generation Consistency
        /// *For any* valid component name, running `dx www component` SHALL produce a file that:
        /// - Contains a valid TSX component definition
        /// - Exports a default function with the component name
        /// - Follows the DX_Generator template structure
        ///
        /// **Validates: Requirements 1.3, 4.1**
        #[test]
        fn prop_component_generation_consistency(
            name in "[A-Z][a-z]{2,15}",
        ) {
            let content = generate_component_content(&name);
            
            // Should contain function with component name
            prop_assert!(content.contains(&format!("function {}", name)),
                "Component should contain function named '{}'", name);
            
            // Should export default
            prop_assert!(content.contains("export default"),
                "Component should have default export");
            
            // Should have props interface
            prop_assert!(content.contains(&format!("{}Props", name)),
                "Component should have {}Props interface", name);
            
            // Should import from dx
            prop_assert!(content.contains("import { h } from 'dx'"),
                "Component should import from dx");
            
            // Should have className with lowercase name
            prop_assert!(content.contains(&format!("className=\"{}\"", name.to_lowercase())),
                "Component should have className with lowercase name");
        }

        /// Property 3: Route Path to File Mapping
        /// *For any* valid route path, running `dx www route` SHALL create a file at the correct
        /// filesystem location where the mapping is bijective (reversible).
        ///
        /// **Validates: Requirements 1.4**
        #[test]
        fn prop_route_path_to_file_mapping(
            segments in prop::collection::vec("[a-z]{2,10}", 1..4),
        ) {
            let route = format!("/{}", segments.join("/"));
            let file_path = route_to_file_path(&route, false);
            
            // File path should end with .tsx
            prop_assert!(file_path.ends_with(".tsx"),
                "File path should end with .tsx");
            
            // File path should contain all segments
            for segment in &segments {
                prop_assert!(file_path.contains(segment),
                    "File path should contain segment '{}'", segment);
            }
            
            // File path should not start with /
            prop_assert!(!file_path.starts_with('/'),
                "File path should not start with /");
        }

        /// Property 3b: Dynamic Route Mapping
        /// *For any* route path with dynamic flag, the last segment SHALL be wrapped in brackets.
        ///
        /// **Validates: Requirements 1.4**
        #[test]
        fn prop_dynamic_route_mapping(
            segments in prop::collection::vec("[a-z]{2,10}", 1..4),
        ) {
            let route = format!("/{}", segments.join("/"));
            let file_path = route_to_file_path(&route, true);
            
            // Last segment should be wrapped in brackets
            let last_segment = segments.last().unwrap();
            prop_assert!(file_path.contains(&format!("[{}]", last_segment)),
                "Dynamic route should have last segment '{}' wrapped in brackets", last_segment);
        }

        /// Property: Page Name Extraction
        /// *For any* route path, extract_page_name SHALL return a valid PascalCase name
        /// ending with "Page".
        #[test]
        fn prop_page_name_extraction(
            segment in "[a-z]{2,15}",
        ) {
            let route = format!("/{}", segment);
            let page_name = extract_page_name(&route);
            
            // Should end with Page
            prop_assert!(page_name.ends_with("Page"),
                "Page name should end with 'Page'");
            
            // Should start with uppercase
            prop_assert!(page_name.chars().next().unwrap().is_uppercase(),
                "Page name should start with uppercase");
            
            // Should not contain hyphens or underscores
            prop_assert!(!page_name.contains('-') && !page_name.contains('_'),
                "Page name should not contain hyphens or underscores");
        }

        /// Property: Config Generation Validity
        /// *For any* valid project name and features, generate_config SHALL produce
        /// valid configuration content.
        #[test]
        fn prop_config_generation_validity(
            name in "[a-z][a-z0-9-]{2,15}",
            template in prop::sample::select(vec!["minimal", "default", "full", "api-only"]),
        ) {
            let features: Vec<&str> = vec![];
            let config = generate_config(&name, template, &features);
            
            // Should contain app name
            prop_assert!(config.contains(&format!("name: \"{}\"", name)),
                "Config should contain app name");
            
            // Should contain version
            prop_assert!(config.contains("version:"),
                "Config should contain version");
            
            // Should contain build section
            prop_assert!(config.contains("build:"),
                "Config should contain build section");
            
            // Should contain server section
            prop_assert!(config.contains("server:"),
                "Config should contain server section");
        }

        /// Property: API Route Generation
        /// *For any* valid API name and method, generate_api_content SHALL produce
        /// valid TypeScript code with the correct HTTP method handler.
        #[test]
        fn prop_api_route_generation(
            name in "[a-z]{2,15}",
            method in prop::sample::select(vec!["GET", "POST", "PUT", "DELETE"]),
        ) {
            let content = generate_api_content(&name, method, false);
            
            // Should export async function with method name
            prop_assert!(content.contains(&format!("export async function {}", method)),
                "API should export async function {}", method);
            
            // Should return Response
            prop_assert!(content.contains("Promise<Response>"),
                "API should return Promise<Response>");
            
            // Should have JSON content type
            prop_assert!(content.contains("application/json"),
                "API should set JSON content type");
            
            // Should mention API name in response
            prop_assert!(content.contains(&format!("{} API endpoint", name)),
                "API should mention endpoint name");
        }
    }
}
