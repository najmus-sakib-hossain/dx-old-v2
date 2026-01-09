//! Icon CLI Commands
//!
//! Commands for searching, listing, and generating icon components.

use anyhow::{Context, Result};
use clap::{Subcommand, ValueEnum};
use console::style;
use serde::{Deserialize, Serialize};

use crate::output::OutputFormat;

/// Framework for component generation
#[derive(Debug, Clone, ValueEnum)]
pub enum Framework {
    React,
    Vue,
    Svelte,
    Solid,
    Qwik,
    Astro,
}

/// Icon subcommands
#[derive(Subcommand, Debug)]
#[command(after_help = r#"EXAMPLES:
    # Search for icons
    dx icon search "arrow"

    # Search within specific icon set
    dx icon search "home" --prefix mdi

    # List all icon sets
    dx icon list

    # Get specific icon
    dx icon get mdi home

    # Generate React component
    dx icon component mdi home --framework react

    # Generate TypeScript component
    dx icon component mdi home --framework react --typescript

    # Show icon statistics
    dx icon stats

    # Output as JSON
    dx icon search "user" --format json
"#)]
pub enum IconCommands {
    /// Search for icons across all icon sets
    Search {
        /// Search query
        query: String,

        /// Maximum number of results
        #[arg(short, long, default_value = "20")]
        limit: usize,

        /// Filter by icon set prefix
        #[arg(short, long)]
        prefix: Option<String>,

        /// Output format
        #[arg(short, long, default_value = "table")]
        format: OutputFormat,
    },

    /// List all available icon sets
    List {
        /// Output format
        #[arg(short, long, default_value = "table")]
        format: OutputFormat,
    },

    /// Get a specific icon by prefix and ID
    Get {
        /// Icon set prefix (e.g., "mdi", "heroicons")
        prefix: String,

        /// Icon ID within the set
        id: String,

        /// Output format
        #[arg(short, long, default_value = "table")]
        format: OutputFormat,
    },

    /// Get sample icons from top icon sets
    Samples {
        /// Number of samples per set
        #[arg(short, long, default_value = "1")]
        count: usize,

        /// Output format (always JSON for samples)
        #[arg(short, long, default_value = "json")]
        format: OutputFormat,
    },

    /// Generate a framework-specific component for an icon
    Component {
        /// Icon set prefix
        prefix: String,

        /// Icon ID
        id: String,

        /// Target framework
        #[arg(short = 'F', long)]
        framework: Framework,

        /// Generate TypeScript (for React, Vue)
        #[arg(short, long)]
        typescript: bool,
    },

    /// Show icon statistics
    Stats {
        /// Output format
        #[arg(short, long, default_value = "table")]
        format: OutputFormat,
    },

    /// Generate an import reference for an icon
    Reference {
        /// Icon set prefix
        prefix: String,

        /// Icon ID
        id: String,

        /// Target framework
        #[arg(short = 'F', long, default_value = "react")]
        framework: Framework,

        /// Generate TypeScript (for React, Vue)
        #[arg(short, long)]
        typescript: bool,

        /// Output format
        #[arg(short, long, default_value = "simple")]
        format: OutputFormat,
    },
}

// JSON response structures
#[derive(Serialize)]
struct IconSearchResult {
    success: bool,
    version: String,
    total: usize,
    results: Vec<IconResult>,
}

#[derive(Serialize)]
struct IconResult {
    id: String,
    prefix: String,
    name: String,
    #[serde(rename = "setName")]
    set_name: String,
    width: u32,
    height: u32,
    body: String,
}

#[derive(Serialize)]
struct IconSetResult {
    prefix: String,
    name: String,
    #[serde(rename = "iconCount")]
    icon_count: u32,
    author: Option<String>,
    license: Option<String>,
}

#[derive(Serialize)]
struct IconListResult {
    success: bool,
    version: String,
    total: usize,
    sets: Vec<IconSetResult>,
}

#[derive(Serialize)]
struct IconGetResult {
    success: bool,
    version: String,
    icon: Option<IconResult>,
    error: Option<String>,
}

#[derive(Serialize)]
struct IconStatsResult {
    success: bool,
    version: String,
    #[serde(rename = "totalSets")]
    total_sets: u32,
    #[serde(rename = "totalIcons")]
    total_icons: u32,
}

#[derive(Serialize, Deserialize)]
struct IconSample {
    id: String,
    prefix: String,
    name: String,
    #[serde(rename = "setName")]
    set_name: String,
    width: u32,
    height: u32,
    body: String,
}

#[derive(Serialize, Deserialize)]
struct IconSamplesResult {
    success: bool,
    samples: Vec<IconSample>,
    #[serde(rename = "generatedAt")]
    generated_at: String,
}

#[derive(Serialize)]
#[allow(dead_code)]
struct ErrorResponse {
    error: String,
    code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    hint: Option<String>,
}

impl IconCommands {
    pub async fn execute(self) -> Result<()> {
        match self {
            IconCommands::Search {
                query,
                limit,
                prefix,
                format,
            } => search_icons(&query, limit, prefix.as_deref(), &format).await,
            IconCommands::List { format } => list_icon_sets(&format).await,
            IconCommands::Get { prefix, id, format } => get_icon(&prefix, &id, &format).await,
            IconCommands::Samples { count, format } => get_samples(count, &format).await,
            IconCommands::Component {
                prefix,
                id,
                framework,
                typescript,
            } => generate_component(&prefix, &id, &framework, typescript).await,
            IconCommands::Stats { format } => show_stats(&format).await,
            IconCommands::Reference {
                prefix,
                id,
                framework,
                typescript,
                format,
            } => generate_reference(&prefix, &id, &framework, typescript, &format).await,
        }
    }
}

async fn search_icons(
    query: &str,
    limit: usize,
    prefix: Option<&str>,
    format: &OutputFormat,
) -> Result<()> {
    let mut reader = dx_icon::icons();

    // Collect results first to avoid borrow issues
    let results: Vec<(String, String, Option<u32>, Option<u32>, String)> = if let Some(prefix) =
        prefix
    {
        // Search within specific set
        reader
            .search_in_set(prefix, query)
            .into_iter()
            .take(limit)
            .map(|icon| {
                (prefix.to_string(), icon.id.clone(), icon.width, icon.height, icon.body.clone())
            })
            .collect()
    } else {
        // Search across all sets
        reader
            .search(query)
            .into_iter()
            .take(limit)
            .map(|(p, icon)| (p, icon.id.clone(), icon.width, icon.height, icon.body.clone()))
            .collect()
    };

    match format {
        OutputFormat::Json => {
            let json_results: Vec<IconResult> = results
                .iter()
                .map(|(prefix, id, width, height, body)| {
                    let set_name = reader
                        .get_set_info(prefix)
                        .map(|e| e.name.clone())
                        .unwrap_or_else(|| prefix.clone());
                    IconResult {
                        id: id.clone(),
                        prefix: prefix.clone(),
                        name: id.clone(),
                        set_name,
                        width: width.unwrap_or(24),
                        height: height.unwrap_or(24),
                        body: body.clone(),
                    }
                })
                .collect();

            let response = IconSearchResult {
                success: true,
                version: env!("CARGO_PKG_VERSION").to_string(),
                total: json_results.len(),
                results: json_results,
            };
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        OutputFormat::Table => {
            println!();
            println!("{} Found {} icons matching \"{}\"", style("🔍").cyan(), results.len(), query);
            println!();
            println!(
                "{:<15} {:<25} {:<10}",
                style("PREFIX").bold(),
                style("ID").bold(),
                style("SIZE").bold()
            );
            println!("{}", "─".repeat(52));

            for (prefix, id, width, height, _body) in &results {
                let size = format!("{}x{}", width.unwrap_or(24), height.unwrap_or(24));
                println!("{:<15} {:<25} {:<10}", prefix, id, size);
            }
        }
        OutputFormat::Simple => {
            for (prefix, id, _width, _height, _body) in &results {
                println!("{}:{}", prefix, id);
            }
        }
    }

    Ok(())
}

async fn list_icon_sets(format: &OutputFormat) -> Result<()> {
    let reader = dx_icon::icons();
    let sets = reader.list_sets();

    match format {
        OutputFormat::Json => {
            let json_sets: Vec<IconSetResult> = sets
                .iter()
                .map(|entry| IconSetResult {
                    prefix: entry.prefix.clone(),
                    name: entry.name.clone(),
                    icon_count: entry.total,
                    author: None,
                    license: None,
                })
                .collect();

            let response = IconListResult {
                success: true,
                version: env!("CARGO_PKG_VERSION").to_string(),
                total: json_sets.len(),
                sets: json_sets,
            };
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        OutputFormat::Table => {
            println!();
            println!("{} {} icon sets available", style("📦").cyan(), sets.len());
            println!();
            println!(
                "{:<15} {:<30} {:>10}",
                style("PREFIX").bold(),
                style("NAME").bold(),
                style("ICONS").bold()
            );
            println!("{}", "─".repeat(57));

            for entry in &sets {
                println!(
                    "{:<15} {:<30} {:>10}",
                    entry.prefix,
                    truncate(&entry.name, 28),
                    entry.total
                );
            }
        }
        OutputFormat::Simple => {
            for entry in &sets {
                println!("{}\t{}\t{}", entry.prefix, entry.name, entry.total);
            }
        }
    }

    Ok(())
}

async fn get_icon(prefix: &str, id: &str, format: &OutputFormat) -> Result<()> {
    let mut reader = dx_icon::icons();

    // Get icon data first to avoid borrow issues
    let icon_data = reader
        .get(prefix, id)
        .map(|icon| (icon.id.clone(), icon.width, icon.height, icon.body.clone(), icon.to_svg(24)));

    match icon_data {
        Some((icon_id, width, height, body, svg)) => {
            let set_name = reader
                .get_set_info(prefix)
                .map(|e| e.name.clone())
                .unwrap_or_else(|| prefix.to_string());

            match format {
                OutputFormat::Json => {
                    let response = IconGetResult {
                        success: true,
                        version: env!("CARGO_PKG_VERSION").to_string(),
                        icon: Some(IconResult {
                            id: icon_id.clone(),
                            prefix: prefix.to_string(),
                            name: icon_id,
                            set_name,
                            width: width.unwrap_or(24),
                            height: height.unwrap_or(24),
                            body,
                        }),
                        error: None,
                    };
                    println!("{}", serde_json::to_string_pretty(&response)?);
                }
                OutputFormat::Table => {
                    println!();
                    println!("{} Icon: {}/{}", style("✓").green(), prefix, id);
                    println!();
                    println!("  Set:    {}", set_name);
                    println!("  Size:   {}x{}", width.unwrap_or(24), height.unwrap_or(24));
                    println!();
                    println!("  SVG Body:");
                    println!("  {}", body);
                }
                OutputFormat::Simple => {
                    // Output just the SVG
                    println!("{}", svg);
                }
            }
        }
        None => {
            match format {
                OutputFormat::Json => {
                    let response = IconGetResult {
                        success: false,
                        version: env!("CARGO_PKG_VERSION").to_string(),
                        icon: None,
                        error: Some(format!("Icon not found: {}/{}", prefix, id)),
                    };
                    println!("{}", serde_json::to_string_pretty(&response)?);
                }
                _ => {
                    println!("{} Icon not found: {}/{}", style("✗").red(), prefix, id);
                }
            }
            return Err(anyhow::anyhow!("Icon not found: {}/{}", prefix, id));
        }
    }

    Ok(())
}

async fn get_samples(count: usize, format: &OutputFormat) -> Result<()> {
    use crate::sample_cache::{cache_keys, SampleCache};

    // Try to get cached samples first
    let cache = SampleCache::new().ok();
    if let Some(ref c) = cache {
        if let Some(cached) = c.get::<IconSamplesResult>(cache_keys::ICON_SAMPLES) {
            // Return cached data
            match format {
                OutputFormat::Json | OutputFormat::Table | OutputFormat::Simple => {
                    println!("{}", serde_json::to_string_pretty(&cached)?);
                }
            }
            return Ok(());
        }
    }

    let mut reader = dx_icon::icons();

    // Collect set info first to avoid borrow issues
    let sets: Vec<_> = reader
        .list_sets()
        .iter()
        .map(|e| (e.prefix.clone(), e.name.clone(), e.total))
        .collect();

    // Get samples from top 20 sets (by icon count)
    let mut sorted_sets = sets.clone();
    sorted_sets.sort_by(|a, b| b.2.cmp(&a.2));

    let mut samples = Vec::new();

    for (prefix, name, _total) in sorted_sets.iter().take(20) {
        // Handle potential failures gracefully - skip failed sets
        if let Some(set) = reader.get_set(prefix) {
            for icon in set.icons.iter().take(count) {
                samples.push(IconSample {
                    id: icon.id.clone(),
                    prefix: prefix.clone(),
                    name: icon.id.clone(),
                    set_name: name.clone(),
                    width: icon.width.unwrap_or(24),
                    height: icon.height.unwrap_or(24),
                    body: icon.body.clone(),
                });
            }
        }
        // If get_set fails, we simply skip that set (error resilience)
    }

    let response = IconSamplesResult {
        success: true,
        samples,
        generated_at: chrono::Utc::now().to_rfc3339(),
    };

    // Cache the results
    if let Some(ref c) = cache {
        let _ = c.set(cache_keys::ICON_SAMPLES, &response);
    }

    match format {
        OutputFormat::Json | OutputFormat::Table | OutputFormat::Simple => {
            // Samples always output JSON
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
    }

    Ok(())
}

async fn generate_component(
    prefix: &str,
    id: &str,
    framework: &Framework,
    typescript: bool,
) -> Result<()> {
    let mut reader = dx_icon::icons();

    let icon = reader
        .get(prefix, id)
        .with_context(|| format!("Icon not found: {}/{}", prefix, id))?;

    let component_name = dx_icon::components::to_pascal_case(id);

    let code = match framework {
        Framework::React => icon.to_react(&component_name, typescript),
        Framework::Vue => icon.to_vue(typescript),
        Framework::Svelte => icon.to_svelte(),
        Framework::Solid => icon.to_solid(&component_name),
        Framework::Qwik => icon.to_qwik(&component_name),
        Framework::Astro => icon.to_astro(),
    };

    println!("{}", code);

    Ok(())
}

async fn show_stats(format: &OutputFormat) -> Result<()> {
    let reader = dx_icon::icons();

    match format {
        OutputFormat::Json => {
            let response = IconStatsResult {
                success: true,
                version: env!("CARGO_PKG_VERSION").to_string(),
                total_sets: reader.total_sets(),
                total_icons: reader.total_icons(),
            };
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        OutputFormat::Table => {
            println!();
            println!("{} Icon Statistics", style("📊").cyan());
            println!();
            println!("  Total Sets:  {}", style(reader.total_sets()).green());
            println!("  Total Icons: {}", style(reader.total_icons()).green());
        }
        OutputFormat::Simple => {
            println!("sets:{}", reader.total_sets());
            println!("icons:{}", reader.total_icons());
        }
    }

    Ok(())
}

fn truncate(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else {
        format!("{}...", &s[..max_len - 3])
    }
}

/// Generate import reference for an icon
async fn generate_reference(
    prefix: &str,
    id: &str,
    framework: &Framework,
    typescript: bool,
    format: &OutputFormat,
) -> Result<()> {
    let mut reader = dx_icon::icons();

    let _icon = reader
        .get(prefix, id)
        .with_context(|| format!("Icon not found: {}/{}", prefix, id))?;

    let component_name = dx_icon::components::to_pascal_case(id);
    let _ext = if typescript { "tsx" } else { "jsx" };

    // Generate import statement based on framework
    let (import_statement, usage) = match framework {
        Framework::React => {
            let import =
                format!("import {{ {} }} from '@dx-icons/{}/{}';", component_name, prefix, id);
            let usage = format!("<{} />", component_name);
            (import, usage)
        }
        Framework::Vue => {
            let import =
                format!("import {} from '@dx-icons/{}/{}.vue';", component_name, prefix, id);
            let usage = format!("<{} />", component_name);
            (import, usage)
        }
        Framework::Svelte => {
            let import =
                format!("import {} from '@dx-icons/{}/{}.svelte';", component_name, prefix, id);
            let usage = format!("<{} />", component_name);
            (import, usage)
        }
        Framework::Solid => {
            let import =
                format!("import {{ {} }} from '@dx-icons/{}/{}';", component_name, prefix, id);
            let usage = format!("<{} />", component_name);
            (import, usage)
        }
        Framework::Qwik => {
            let import =
                format!("import {{ {} }} from '@dx-icons/{}/{}';", component_name, prefix, id);
            let usage = format!("<{} />", component_name);
            (import, usage)
        }
        Framework::Astro => {
            let import =
                format!("import {} from '@dx-icons/{}/{}.astro';", component_name, prefix, id);
            let usage = format!("<{} />", component_name);
            (import, usage)
        }
    };

    #[derive(Serialize)]
    struct ReferenceResult {
        success: bool,
        version: String,
        reference: String,
        #[serde(rename = "importStatement")]
        import_statement: String,
        usage: String,
        #[serde(rename = "componentName")]
        component_name: String,
        framework: String,
    }

    match format {
        OutputFormat::Json => {
            let response = ReferenceResult {
                success: true,
                version: env!("CARGO_PKG_VERSION").to_string(),
                reference: format!("icon:{}:{}", prefix, id),
                import_statement: import_statement.clone(),
                usage: usage.clone(),
                component_name: component_name.clone(),
                framework: format!("{:?}", framework).to_lowercase(),
            };
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        OutputFormat::Table => {
            println!();
            println!("{} Icon Reference: {}/{}", style("✓").green(), prefix, id);
            println!();
            println!("  Reference:  {}", style(format!("icon:{}:{}", prefix, id)).cyan());
            println!("  Component:  {}", component_name);
            println!("  Framework:  {:?}", framework);
            println!();
            println!("  Import:");
            println!("    {}", style(&import_statement).green());
            println!();
            println!("  Usage:");
            println!("    {}", style(&usage).green());
        }
        OutputFormat::Simple => {
            println!("{}", import_statement);
        }
    }

    Ok(())
}
