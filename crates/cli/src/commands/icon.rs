//! Icon CLI Commands
//!
//! Commands for searching, listing, and generating icon components.

use anyhow::{Context, Result};
use clap::{Subcommand, ValueEnum};
use console::style;
use serde::Serialize;

/// Output format for CLI commands
#[derive(Debug, Clone, ValueEnum, Default)]
pub enum OutputFormat {
    /// Human-readable table format
    #[default]
    Table,
    /// JSON format for programmatic consumption
    Json,
    /// Minimal text format for scripting
    Simple,
}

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
}

// JSON response structures
#[derive(Serialize)]
struct IconSearchResult {
    success: bool,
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
    total: usize,
    sets: Vec<IconSetResult>,
}

#[derive(Serialize)]
struct IconGetResult {
    success: bool,
    icon: Option<IconResult>,
    error: Option<String>,
}

#[derive(Serialize)]
struct IconStatsResult {
    success: bool,
    #[serde(rename = "totalSets")]
    total_sets: u32,
    #[serde(rename = "totalIcons")]
    total_icons: u32,
}

#[derive(Serialize)]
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

#[derive(Serialize)]
struct IconSamplesResult {
    success: bool,
    samples: Vec<IconSample>,
    #[serde(rename = "generatedAt")]
    generated_at: String,
}

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
    code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    hint: Option<String>,
}

impl IconCommands {
    pub async fn execute(self) -> Result<()> {
        match self {
            IconCommands::Search { query, limit, prefix, format } => {
                search_icons(&query, limit, prefix.as_deref(), &format).await
            }
            IconCommands::List { format } => {
                list_icon_sets(&format).await
            }
            IconCommands::Get { prefix, id, format } => {
                get_icon(&prefix, &id, &format).await
            }
            IconCommands::Samples { count, format } => {
                get_samples(count, &format).await
            }
            IconCommands::Component { prefix, id, framework, typescript } => {
                generate_component(&prefix, &id, &framework, typescript).await
            }
            IconCommands::Stats { format } => {
                show_stats(&format).await
            }
        }
    }
}

async fn search_icons(query: &str, limit: usize, prefix: Option<&str>, format: &OutputFormat) -> Result<()> {
    let mut reader = dx_icon::icons();

    let results: Vec<(String, &dx_icon::Icon)> = if let Some(prefix) = prefix {
        // Search within specific set
        reader.search_in_set(prefix, query)
            .into_iter()
            .take(limit)
            .map(|icon| (prefix.to_string(), icon))
            .collect()
    } else {
        // Search across all sets
        reader.search(query)
            .into_iter()
            .take(limit)
            .collect()
    };

    match format {
        OutputFormat::Json => {
            let json_results: Vec<IconResult> = results.iter().map(|(prefix, icon)| {
                let set_name = reader.get_set_info(prefix)
                    .map(|e| e.name.clone())
                    .unwrap_or_else(|| prefix.clone());
                IconResult {
                    id: icon.id.clone(),
                    prefix: prefix.clone(),
                    name: icon.id.clone(),
                    set_name,
                    width: icon.width.unwrap_or(24),
                    height: icon.height.unwrap_or(24),
                    body: icon.body.clone(),
                }
            }).collect();

            let response = IconSearchResult {
                success: true,
                total: json_results.len(),
                results: json_results,
            };
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        OutputFormat::Table => {
            println!();
            println!("{} Found {} icons matching \"{}\"", style("🔍").cyan(), results.len(), query);
            println!();
            println!("{:<15} {:<25} {:<10}", 
                style("PREFIX").bold(), 
                style("ID").bold(),
                style("SIZE").bold()
            );
            println!("{}", "─".repeat(52));
            
            for (prefix, icon) in &results {
                let size = format!("{}x{}", icon.width.unwrap_or(24), icon.height.unwrap_or(24));
                println!("{:<15} {:<25} {:<10}", prefix, icon.id, size);
            }
        }
        OutputFormat::Simple => {
            for (prefix, icon) in &results {
                println!("{}:{}", prefix, icon.id);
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
            let json_sets: Vec<IconSetResult> = sets.iter().map(|entry| {
                IconSetResult {
                    prefix: entry.prefix.clone(),
                    name: entry.name.clone(),
                    icon_count: entry.count,
                    author: entry.author.clone(),
                    license: entry.license.clone(),
                }
            }).collect();

            let response = IconListResult {
                success: true,
                total: json_sets.len(),
                sets: json_sets,
            };
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        OutputFormat::Table => {
            println!();
            println!("{} {} icon sets available", style("📦").cyan(), sets.len());
            println!();
            println!("{:<15} {:<30} {:>10}", 
                style("PREFIX").bold(), 
                style("NAME").bold(),
                style("ICONS").bold()
            );
            println!("{}", "─".repeat(57));
            
            for entry in &sets {
                println!("{:<15} {:<30} {:>10}", 
                    entry.prefix, 
                    truncate(&entry.name, 28),
                    entry.count
                );
            }
        }
        OutputFormat::Simple => {
            for entry in &sets {
                println!("{}\t{}\t{}", entry.prefix, entry.name, entry.count);
            }
        }
    }

    Ok(())
}

async fn get_icon(prefix: &str, id: &str, format: &OutputFormat) -> Result<()> {
    let mut reader = dx_icon::icons();

    match reader.get(prefix, id) {
        Some(icon) => {
            let set_name = reader.get_set_info(prefix)
                .map(|e| e.name.clone())
                .unwrap_or_else(|| prefix.to_string());

            match format {
                OutputFormat::Json => {
                    let response = IconGetResult {
                        success: true,
                        icon: Some(IconResult {
                            id: icon.id.clone(),
                            prefix: prefix.to_string(),
                            name: icon.id.clone(),
                            set_name,
                            width: icon.width.unwrap_or(24),
                            height: icon.height.unwrap_or(24),
                            body: icon.body.clone(),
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
                    println!("  Size:   {}x{}", icon.width.unwrap_or(24), icon.height.unwrap_or(24));
                    println!();
                    println!("  SVG Body:");
                    println!("  {}", icon.body);
                }
                OutputFormat::Simple => {
                    // Output just the SVG
                    println!("{}", icon.to_svg(24));
                }
            }
        }
        None => {
            match format {
                OutputFormat::Json => {
                    let response = IconGetResult {
                        success: false,
                        icon: None,
                        error: Some(format!("Icon not found: {}/{}", prefix, id)),
                    };
                    println!("{}", serde_json::to_string_pretty(&response)?);
                }
                _ => {
                    println!("{} Icon not found: {}/{}", style("✗").red(), prefix, id);
                }
            }
            std::process::exit(2);
        }
    }

    Ok(())
}

async fn get_samples(count: usize, format: &OutputFormat) -> Result<()> {
    let mut reader = dx_icon::icons();
    let sets = reader.list_sets();
    
    // Get samples from top 20 sets (by icon count)
    let mut sorted_sets: Vec<_> = sets.iter().collect();
    sorted_sets.sort_by(|a, b| b.count.cmp(&a.count));
    
    let mut samples = Vec::new();
    
    for entry in sorted_sets.iter().take(20) {
        if let Some(set) = reader.get_set(&entry.prefix) {
            for icon in set.icons.iter().take(count) {
                samples.push(IconSample {
                    id: icon.id.clone(),
                    prefix: entry.prefix.clone(),
                    name: icon.id.clone(),
                    set_name: entry.name.clone(),
                    width: icon.width.unwrap_or(24),
                    height: icon.height.unwrap_or(24),
                    body: icon.body.clone(),
                });
            }
        }
    }

    let response = IconSamplesResult {
        success: true,
        samples,
        generated_at: chrono::Utc::now().to_rfc3339(),
    };

    match format {
        OutputFormat::Json | OutputFormat::Table | OutputFormat::Simple => {
            // Samples always output JSON
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
    }

    Ok(())
}

async fn generate_component(prefix: &str, id: &str, framework: &Framework, typescript: bool) -> Result<()> {
    let mut reader = dx_icon::icons();

    let icon = reader.get(prefix, id)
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
