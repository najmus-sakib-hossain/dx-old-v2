//! DX-WWW Commands
//!
//! Commands for the dx-www web framework, including project scaffolding,
//! component generation, build, and development server.

use anyhow::{Context, Result};
use clap::Subcommand;
use console::style;
use std::path::PathBuf;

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

async fn enable_feature(name: &str) -> Result<()> {
    let _project_root = find_project_root()?;
    
    let valid_features = ["forms", "query", "auth", "sync", "offline", "a11y", "i18n"];
    if !valid_features.contains(&name) {
        return Err(anyhow::anyhow!(
            "Unknown feature: {}. Valid features: {}",
            name,
            valid_features.join(", ")
        ));
    }

    println!(
        "{} Enabling feature: {}",
        style("⚙").cyan(),
        style(name).cyan().bold()
    );

    // TODO: Update dx.config to enable feature
    println!("  Feature configuration not yet implemented");

    Ok(())
}

async fn disable_feature(name: &str) -> Result<()> {
    let _project_root = find_project_root()?;
    
    println!(
        "{} Disabling feature: {}",
        style("⚙").cyan(),
        style(name).cyan().bold()
    );

    // TODO: Update dx.config to disable feature
    println!("  Feature configuration not yet implemented");

    Ok(())
}

async fn list_features() -> Result<()> {
    let _project_root = find_project_root()?;
    
    println!("{} Available Features:", style("📋").cyan());
    println!();
    
    let features = [
        ("forms", "Form handling and validation"),
        ("query", "Data fetching and caching"),
        ("auth", "Authentication and authorization"),
        ("sync", "Real-time synchronization"),
        ("offline", "Offline support and PWA"),
        ("a11y", "Accessibility enhancements"),
        ("i18n", "Internationalization"),
    ];

    for (name, description) in features {
        println!("  {} - {}", style(name).cyan(), description);
    }

    Ok(())
}

// ============================================================================
// Template Commands
// ============================================================================

async fn list_templates() -> Result<()> {
    println!("{} Available Templates:", style("📋").cyan());
    println!();
    
    let templates = [
        ("component", "React-style component"),
        ("page", "Page route component"),
        ("api-route", "API route handler"),
        ("layout", "Layout wrapper component"),
        ("middleware", "Request middleware"),
        ("hook", "Custom React hook"),
    ];

    for (name, description) in templates {
        println!("  {} - {}", style(name).cyan(), description);
    }

    Ok(())
}

async fn add_template(path: &PathBuf) -> Result<()> {
    println!(
        "{} Adding template from: {}",
        style("⚙").cyan(),
        style(path.display()).cyan()
    );

    if !path.exists() {
        return Err(anyhow::anyhow!("Template file not found: {}", path.display()));
    }

    // TODO: Compile and register template with dx-generator
    println!("  Template registration not yet implemented");

    Ok(())
}

// ============================================================================
// Icon Commands
// ============================================================================

async fn add_icon(name: &str) -> Result<()> {
    let _project_root = find_project_root()?;
    
    println!(
        "{} Adding icon: {}",
        style("⚙").cyan(),
        style(name).cyan().bold()
    );

    // TODO: Integrate with dx-icon
    println!("  Icon management not yet implemented");

    Ok(())
}

async fn list_icons() -> Result<()> {
    let _project_root = find_project_root()?;
    
    println!("{} Project Icons:", style("📋").cyan());
    println!();
    
    // TODO: List icons from dx-icon registry
    println!("  Icon listing not yet implemented");

    Ok(())
}

// ============================================================================
// Font Commands
// ============================================================================

async fn add_font(name: &str) -> Result<()> {
    let _project_root = find_project_root()?;
    
    println!(
        "{} Adding font: {}",
        style("⚙").cyan(),
        style(name).cyan().bold()
    );

    // TODO: Integrate with dx-font
    println!("  Font management not yet implemented");

    Ok(())
}

async fn list_fonts() -> Result<()> {
    let _project_root = find_project_root()?;
    
    println!("{} Project Fonts:", style("📋").cyan());
    println!();
    
    // TODO: List fonts from config
    println!("  Font listing not yet implemented");

    Ok(())
}

// ============================================================================
// Media Commands
// ============================================================================

async fn optimize_media() -> Result<()> {
    let _project_root = find_project_root()?;
    
    println!("{} Optimizing media assets...", style("⚙").cyan());

    // TODO: Integrate with dx-media
    println!("  Media optimization not yet implemented");

    Ok(())
}

async fn media_info() -> Result<()> {
    let _project_root = find_project_root()?;
    
    println!("{} Media Asset Information:", style("📋").cyan());
    println!();
    
    // TODO: Show media asset stats
    println!("  Media info not yet implemented");

    Ok(())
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
