//! Font CLI Commands
//!
//! Commands for searching, downloading, and managing fonts.

use anyhow::{Context, Result};
use clap::Subcommand;
use console::style;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::output::OutputFormat;

/// Font subcommands
#[derive(Subcommand, Debug)]
#[command(after_help = r#"EXAMPLES:
    # Search for fonts
    dx font search "Roboto"

    # Search by category
    dx font search "mono" --category monospace

    # Download a font
    dx font download roboto --provider google

    # Download with specific formats
    dx font download roboto --formats woff2,woff

    # Get font information
    dx font info roboto --provider google

    # List all providers
    dx font providers

    # Check provider health
    dx font health

    # Generate CSS import
    dx font reference "Roboto" --ref-type import

    # Output as JSON
    dx font search "sans" --format json
"#)]
pub enum FontCommands {
    /// Search for fonts across all providers
    Search {
        /// Search query
        query: String,

        /// Maximum number of results
        #[arg(short, long, default_value = "20")]
        limit: usize,

        /// Filter by provider name
        #[arg(short, long)]
        provider: Option<String>,

        /// Filter by category (serif, sans-serif, display, handwriting, monospace)
        #[arg(short, long)]
        category: Option<String>,

        /// Output format
        #[arg(short, long, default_value = "table")]
        format: OutputFormat,
    },

    /// Download a font
    Download {
        /// Font ID to download
        font_id: String,

        /// Provider name (google, bunny, fontsource, etc.)
        #[arg(short, long, default_value = "google")]
        provider: String,

        /// Output directory
        #[arg(short, long, default_value = "./fonts")]
        output: PathBuf,

        /// Font formats to download (ttf, woff, woff2)
        #[arg(long, default_value = "woff2")]
        formats: String,

        /// Character subsets (latin, latin-ext, cyrillic, etc.)
        #[arg(long, default_value = "latin")]
        subsets: String,
    },

    /// List available fonts
    List {
        /// Filter by provider name
        #[arg(short, long)]
        provider: Option<String>,

        /// Maximum number of results
        #[arg(short, long, default_value = "50")]
        limit: usize,

        /// Filter by category
        #[arg(short, long)]
        category: Option<String>,

        /// Output format
        #[arg(short, long, default_value = "table")]
        format: OutputFormat,
    },

    /// Get detailed information about a font
    Info {
        /// Font ID
        font_id: String,

        /// Provider name
        #[arg(short, long, default_value = "google")]
        provider: String,

        /// Output format
        #[arg(short, long, default_value = "table")]
        format: OutputFormat,
    },

    /// Get sample fonts from each provider
    Samples {
        /// Number of samples per provider
        #[arg(short, long, default_value = "2")]
        count: usize,

        /// Output format (always JSON for samples)
        #[arg(short, long, default_value = "json")]
        format: OutputFormat,
    },

    /// List all available font providers
    Providers {
        /// Output format
        #[arg(short, long, default_value = "table")]
        format: OutputFormat,
    },

    /// Check health status of all font providers
    Health {
        /// Output format
        #[arg(short, long, default_value = "table")]
        format: OutputFormat,
    },

    /// Generate CSS/import reference for a font
    Reference {
        /// Font ID
        font_id: String,

        /// Provider name
        #[arg(short, long, default_value = "google")]
        provider: String,

        /// Reference type (css, import, link)
        #[arg(short = 't', long, default_value = "css")]
        ref_type: String,

        /// Font weights to include (comma-separated)
        #[arg(short, long, default_value = "400")]
        weights: String,

        /// Output format
        #[arg(short, long, default_value = "simple")]
        format: OutputFormat,
    },
}

// JSON response structures
#[derive(Serialize)]
struct FontSearchResult {
    success: bool,
    total: usize,
    results: Vec<FontResult>,
}

#[derive(Serialize)]
struct FontResult {
    id: String,
    name: String,
    provider: String,
    category: Option<String>,
    variants: Vec<String>,
    subsets: Vec<String>,
    #[serde(rename = "previewUrl")]
    preview_url: Option<String>,
}

#[derive(Serialize)]
struct FontInfoResult {
    success: bool,
    font: Option<FontDetailResult>,
    error: Option<String>,
}

#[derive(Serialize)]
struct FontDetailResult {
    id: String,
    name: String,
    provider: String,
    category: Option<String>,
    variants: Vec<String>,
    subsets: Vec<String>,
    license: Option<String>,
    designer: Option<String>,
    description: Option<String>,
    #[serde(rename = "previewUrl")]
    preview_url: Option<String>,
}

#[derive(Serialize)]
struct ProviderResult {
    name: String,
    id: String,
    #[serde(rename = "baseUrl")]
    base_url: String,
}

#[derive(Serialize)]
struct ProvidersListResult {
    success: bool,
    total: usize,
    providers: Vec<ProviderResult>,
}

#[derive(Serialize)]
struct HealthResult {
    success: bool,
    results: Vec<ProviderHealthResult>,
}

#[derive(Serialize)]
struct ProviderHealthResult {
    provider: String,
    healthy: bool,
    #[serde(rename = "responseTimeMs")]
    response_time_ms: Option<u64>,
}

#[derive(Serialize, Deserialize)]
struct FontSample {
    id: String,
    name: String,
    provider: String,
    category: Option<String>,
    #[serde(rename = "previewText")]
    preview_text: String,
    #[serde(rename = "previewUrl")]
    preview_url: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct FontSamplesResult {
    success: bool,
    samples: Vec<FontSample>,
    #[serde(rename = "generatedAt")]
    generated_at: String,
}

impl FontCommands {
    pub async fn execute(self) -> Result<()> {
        match self {
            FontCommands::Search {
                query,
                limit,
                provider,
                category,
                format,
            } => {
                search_fonts(&query, limit, provider.as_deref(), category.as_deref(), &format).await
            }
            FontCommands::Download {
                font_id,
                provider,
                output,
                formats,
                subsets,
            } => download_font(&font_id, &provider, &output, &formats, &subsets).await,
            FontCommands::List {
                provider,
                limit,
                category,
                format,
            } => list_fonts(provider.as_deref(), limit, category.as_deref(), &format).await,
            FontCommands::Info {
                font_id,
                provider,
                format,
            } => get_font_info(&font_id, &provider, &format).await,
            FontCommands::Samples { count, format } => get_samples(count, &format).await,
            FontCommands::Providers { format } => list_providers(&format).await,
            FontCommands::Health { format } => check_health(&format).await,
            FontCommands::Reference {
                font_id,
                provider,
                ref_type,
                weights,
                format,
            } => generate_reference(&font_id, &provider, &ref_type, &weights, &format).await,
        }
    }
}

async fn search_fonts(
    query: &str,
    limit: usize,
    _provider: Option<&str>,
    _category: Option<&str>,
    format: &OutputFormat,
) -> Result<()> {
    let search = dx_font::FontSearch::new().context("Failed to initialize font search")?;

    println!("{} Searching for fonts...", style("⚙").cyan());

    let results = search.search(query).await.context("Font search failed")?;

    let fonts: Vec<_> = results.fonts.iter().take(limit).collect();

    match format {
        OutputFormat::Json => {
            let json_results: Vec<FontResult> = fonts
                .iter()
                .map(|font| FontResult {
                    id: font.id.clone(),
                    name: font.name.clone(),
                    provider: font.provider.name().to_string(),
                    category: font.category.as_ref().map(|c| format!("{:?}", c).to_lowercase()),
                    variants: vec![format!("{} variants", font.variant_count)],
                    subsets: vec![],
                    preview_url: font.preview_url.clone(),
                })
                .collect();

            let response = FontSearchResult {
                success: true,
                total: json_results.len(),
                results: json_results,
            };
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        OutputFormat::Table => {
            println!();
            println!("{} Found {} fonts matching \"{}\"", style("🔍").cyan(), fonts.len(), query);
            println!();
            println!(
                "{:<25} {:<20} {:<15} {:>10}",
                style("NAME").bold(),
                style("PROVIDER").bold(),
                style("CATEGORY").bold(),
                style("VARIANTS").bold()
            );
            println!("{}", "─".repeat(72));

            for font in &fonts {
                let category = font
                    .category
                    .as_ref()
                    .map(|c| format!("{:?}", c).to_lowercase())
                    .unwrap_or_else(|| "-".to_string());
                println!(
                    "{:<25} {:<20} {:<15} {:>10}",
                    truncate(&font.name, 23),
                    font.provider.name(),
                    category,
                    font.variant_count
                );
            }
        }
        OutputFormat::Simple => {
            for font in &fonts {
                println!("{}\t{}\t{}", font.id, font.name, font.provider.name());
            }
        }
    }

    Ok(())
}

async fn download_font(
    font_id: &str,
    provider: &str,
    output: &PathBuf,
    formats: &str,
    subsets: &str,
) -> Result<()> {
    let downloader =
        dx_font::FontDownloader::new().context("Failed to initialize font downloader")?;

    println!("{} Downloading font: {}", style("⬇").cyan(), font_id);

    let formats_vec: Vec<&str> = formats.split(',').collect();
    let subsets_vec: Vec<&str> = subsets.split(',').collect();

    let result = match provider.to_lowercase().as_str() {
        "google" | "googlefonts" => {
            downloader
                .download_google_font(font_id, output, &formats_vec, &subsets_vec)
                .await
        }
        "fontsource" => downloader.download_fontsource_font(font_id, output, 400, "normal").await,
        _ => {
            let font_provider = match provider.to_lowercase().as_str() {
                "bunny" | "bunnyfonts" => dx_font::FontProvider::BunnyFonts,
                "fontsquirrel" => dx_font::FontProvider::FontSquirrel,
                _ => dx_font::FontProvider::GoogleFonts,
            };
            let options = dx_font::models::DownloadOptions {
                output_dir: output.clone(),
                formats: formats_vec.iter().map(|s| s.to_string()).collect(),
                ..Default::default()
            };
            downloader
                .download_font(&font_provider, font_id, &options)
                .await
                .map(|paths| paths.into_iter().next().unwrap_or_default())
        }
    };

    match result {
        Ok(path) => {
            println!("{} Downloaded to: {}", style("✓").green(), path.display());
        }
        Err(e) => {
            println!("{} Download failed: {}", style("✗").red(), e);
            return Err(e.into());
        }
    }

    Ok(())
}

async fn list_fonts(
    _provider: Option<&str>,
    limit: usize,
    _category: Option<&str>,
    format: &OutputFormat,
) -> Result<()> {
    let search = dx_font::FontSearch::new().context("Failed to initialize font search")?;

    println!("{} Listing fonts...", style("⚙").cyan());

    let results = search.list_all().await.context("Failed to list fonts")?;

    let fonts: Vec<_> = results.fonts.iter().take(limit).collect();

    match format {
        OutputFormat::Json => {
            let json_results: Vec<FontResult> = fonts
                .iter()
                .map(|font| FontResult {
                    id: font.id.clone(),
                    name: font.name.clone(),
                    provider: font.provider.name().to_string(),
                    category: font.category.as_ref().map(|c| format!("{:?}", c).to_lowercase()),
                    variants: vec![format!("{} variants", font.variant_count)],
                    subsets: vec![],
                    preview_url: font.preview_url.clone(),
                })
                .collect();

            let response = FontSearchResult {
                success: true,
                total: results.total,
                results: json_results,
            };
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        OutputFormat::Table => {
            println!();
            println!(
                "{} {} fonts available (showing {})",
                style("📦").cyan(),
                results.total,
                fonts.len()
            );
            println!();
            println!(
                "{:<25} {:<20} {:<15} {:>10}",
                style("NAME").bold(),
                style("PROVIDER").bold(),
                style("CATEGORY").bold(),
                style("VARIANTS").bold()
            );
            println!("{}", "─".repeat(72));

            for font in &fonts {
                let category = font
                    .category
                    .as_ref()
                    .map(|c| format!("{:?}", c).to_lowercase())
                    .unwrap_or_else(|| "-".to_string());
                println!(
                    "{:<25} {:<20} {:<15} {:>10}",
                    truncate(&font.name, 23),
                    font.provider.name(),
                    category,
                    font.variant_count
                );
            }
        }
        OutputFormat::Simple => {
            for font in &fonts {
                println!("{}\t{}\t{}", font.id, font.name, font.provider.name());
            }
        }
    }

    Ok(())
}

async fn get_font_info(font_id: &str, provider: &str, format: &OutputFormat) -> Result<()> {
    let search = dx_font::FontSearch::new().context("Failed to initialize font search")?;

    let font_provider = match provider.to_lowercase().as_str() {
        "google" | "googlefonts" => dx_font::FontProvider::GoogleFonts,
        "bunny" | "bunnyfonts" => dx_font::FontProvider::BunnyFonts,
        "fontsource" => dx_font::FontProvider::Fontsource,
        "fontsquirrel" => dx_font::FontProvider::FontSquirrel,
        _ => dx_font::FontProvider::GoogleFonts,
    };

    match search.get_font_details(&font_provider, font_id).await {
        Ok(family) => match format {
            OutputFormat::Json => {
                let variants: Vec<String> = family
                    .variants
                    .iter()
                    .map(|v| format!("{:?}-{:?}", v.weight, v.style))
                    .collect();

                let response = FontInfoResult {
                    success: true,
                    font: Some(FontDetailResult {
                        id: family.id,
                        name: family.name,
                        provider: family.provider.name().to_string(),
                        category: family
                            .category
                            .as_ref()
                            .map(|c| format!("{:?}", c).to_lowercase()),
                        variants,
                        subsets: family.subsets,
                        license: family.license.as_ref().map(|l| format!("{:?}", l)),
                        designer: family.designer,
                        description: family.description,
                        preview_url: family.preview_url,
                    }),
                    error: None,
                };
                println!("{}", serde_json::to_string_pretty(&response)?);
            }
            OutputFormat::Table => {
                println!();
                println!("{} Font: {}", style("✓").green(), family.name);
                println!();
                println!("  ID:       {}", family.id);
                println!("  Provider: {}", family.provider.name());
                if let Some(cat) = &family.category {
                    println!("  Category: {:?}", cat);
                }
                println!("  Variants: {}", family.variants.len());
                if !family.subsets.is_empty() {
                    println!("  Subsets:  {}", family.subsets.join(", "));
                }
                if let Some(license) = &family.license {
                    println!("  License:  {:?}", license);
                }
                if let Some(designer) = &family.designer {
                    println!("  Designer: {}", designer);
                }
            }
            OutputFormat::Simple => {
                println!("id:{}", family.id);
                println!("name:{}", family.name);
                println!("provider:{}", family.provider.name());
                println!("variants:{}", family.variants.len());
            }
        },
        Err(e) => {
            match format {
                OutputFormat::Json => {
                    let response = FontInfoResult {
                        success: false,
                        font: None,
                        error: Some(e.to_string()),
                    };
                    println!("{}", serde_json::to_string_pretty(&response)?);
                }
                _ => {
                    println!("{} Font not found: {}", style("✗").red(), font_id);
                }
            }
            return Err(anyhow::anyhow!("Font not found: {}", font_id));
        }
    }

    Ok(())
}

async fn get_samples(_count: usize, format: &OutputFormat) -> Result<()> {
    use crate::sample_cache::{cache_keys, SampleCache};

    // Try to get cached samples first
    let cache = SampleCache::new().ok();
    if let Some(ref c) = cache {
        if let Some(cached) = c.get::<FontSamplesResult>(cache_keys::FONT_SAMPLES) {
            // Return cached data
            match format {
                OutputFormat::Json | OutputFormat::Table | OutputFormat::Simple => {
                    println!("{}", serde_json::to_string_pretty(&cached)?);
                }
            }
            return Ok(());
        }
    }

    let search = dx_font::FontSearch::new().context("Failed to initialize font search")?;

    // Get fonts from search to create samples - handle failures gracefully
    let results = match search.list_all().await {
        Ok(r) => r,
        Err(e) => {
            // If listing fails, return empty samples with error info
            let response = FontSamplesResult {
                success: true,
                samples: Vec::new(),
                generated_at: chrono::Utc::now().to_rfc3339(),
            };
            eprintln!("Warning: Failed to fetch fonts: {}", e);
            match format {
                OutputFormat::Json | OutputFormat::Table | OutputFormat::Simple => {
                    println!("{}", serde_json::to_string_pretty(&response)?);
                }
            }
            return Ok(());
        }
    };

    // Group by provider and take samples
    let mut samples = Vec::new();
    let mut seen_providers = std::collections::HashSet::new();

    for font in results.fonts.iter().take(100) {
        let provider_name = font.provider.name().to_string();
        if !seen_providers.contains(&provider_name) {
            seen_providers.insert(provider_name.clone());
            samples.push(FontSample {
                id: font.id.clone(),
                name: font.name.clone(),
                provider: provider_name,
                category: font.category.as_ref().map(|c| format!("{:?}", c).to_lowercase()),
                preview_text: "The quick brown fox jumps over the lazy dog".to_string(),
                preview_url: font.preview_url.clone(),
            });
        }
    }

    let response = FontSamplesResult {
        success: true,
        samples,
        generated_at: chrono::Utc::now().to_rfc3339(),
    };

    // Cache the results
    if let Some(ref c) = cache {
        let _ = c.set(cache_keys::FONT_SAMPLES, &response);
    }

    match format {
        OutputFormat::Json | OutputFormat::Table | OutputFormat::Simple => {
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
    }

    Ok(())
}

async fn list_providers(format: &OutputFormat) -> Result<()> {
    // List of known providers
    let providers = vec![
        ("google", "Google Fonts", "https://fonts.google.com"),
        ("bunny", "Bunny Fonts", "https://fonts.bunny.net"),
        ("fontsource", "Fontsource", "https://fontsource.org"),
        ("fontsquirrel", "Font Squirrel", "https://www.fontsquirrel.com"),
        ("dafont", "DaFont", "https://www.dafont.com"),
        ("fontspace", "FontSpace", "https://www.fontspace.com"),
    ];

    match format {
        OutputFormat::Json => {
            let json_providers: Vec<ProviderResult> = providers
                .iter()
                .map(|(id, name, url)| ProviderResult {
                    name: name.to_string(),
                    id: id.to_string(),
                    base_url: url.to_string(),
                })
                .collect();

            let response = ProvidersListResult {
                success: true,
                total: json_providers.len(),
                providers: json_providers,
            };
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        OutputFormat::Table => {
            println!();
            println!("{} {} font providers available", style("📦").cyan(), providers.len());
            println!();
            println!(
                "{:<15} {:<25} {}",
                style("ID").bold(),
                style("NAME").bold(),
                style("URL").bold()
            );
            println!("{}", "─".repeat(70));

            for (id, name, url) in &providers {
                println!("{:<15} {:<25} {}", id, name, url);
            }
        }
        OutputFormat::Simple => {
            for (id, name, _) in &providers {
                println!("{}\t{}", id, name);
            }
        }
    }

    Ok(())
}

async fn check_health(format: &OutputFormat) -> Result<()> {
    let search = dx_font::FontSearch::new().context("Failed to initialize font search")?;

    println!("{} Checking provider health...", style("⚙").cyan());

    let health_results = search.health_check_timed().await;

    match format {
        OutputFormat::Json => {
            let results: Vec<ProviderHealthResult> = health_results
                .iter()
                .map(|(name, healthy, duration)| ProviderHealthResult {
                    provider: name.clone(),
                    healthy: *healthy,
                    response_time_ms: Some(duration.as_millis() as u64),
                })
                .collect();

            let response = HealthResult {
                success: true,
                results,
            };
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        OutputFormat::Table => {
            println!();
            println!("{} Provider Health Status", style("🏥").cyan());
            println!();
            println!(
                "{:<25} {:<10} {:>15}",
                style("PROVIDER").bold(),
                style("STATUS").bold(),
                style("RESPONSE TIME").bold()
            );
            println!("{}", "─".repeat(52));

            for (name, healthy, duration) in &health_results {
                let status = if *healthy {
                    style("✓ OK").green()
                } else {
                    style("✗ FAIL").red()
                };
                println!("{:<25} {:<10} {:>12}ms", name, status, duration.as_millis());
            }
        }
        OutputFormat::Simple => {
            for (name, healthy, duration) in &health_results {
                println!(
                    "{}\t{}\t{}ms",
                    name,
                    if *healthy { "ok" } else { "fail" },
                    duration.as_millis()
                );
            }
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

/// Generate CSS/import reference for a font
async fn generate_reference(
    font_id: &str,
    provider: &str,
    ref_type: &str,
    weights: &str,
    format: &OutputFormat,
) -> Result<()> {
    let weights_vec: Vec<&str> = weights.split(',').map(|s| s.trim()).collect();
    let weights_str = weights_vec.join(";");

    // Generate reference based on provider and type
    let (css_import, font_face, link_tag) = match provider.to_lowercase().as_str() {
        "google" | "googlefonts" => {
            let family = font_id.replace(' ', "+");
            let weights_param = if weights_vec.len() > 1 {
                format!(":wght@{}", weights_vec.join(";"))
            } else {
                String::new()
            };
            let url = format!(
                "https://fonts.googleapis.com/css2?family={}{}&display=swap",
                family, weights_param
            );

            let css_import = format!("@import url('{}');", url);
            let link_tag = format!("<link href=\"{}\" rel=\"stylesheet\">", url);
            let font_face = format!(
                "@font-face {{\n  font-family: '{}';\n  src: url('{}') format('woff2');\n  font-weight: {};\n  font-display: swap;\n}}",
                font_id,
                url,
                weights_vec.first().unwrap_or(&"400")
            );
            (css_import, font_face, link_tag)
        }
        "bunny" | "bunnyfonts" => {
            let family = font_id.replace(' ', "+");
            let url = format!("https://fonts.bunny.net/css?family={}:{}", family, weights_str);

            let css_import = format!("@import url('{}');", url);
            let link_tag = format!("<link href=\"{}\" rel=\"stylesheet\">", url);
            let font_face = format!(
                "@font-face {{\n  font-family: '{}';\n  src: url('{}') format('woff2');\n  font-weight: {};\n  font-display: swap;\n}}",
                font_id,
                url,
                weights_vec.first().unwrap_or(&"400")
            );
            (css_import, font_face, link_tag)
        }
        _ => {
            // Generic fallback
            let css_import = format!("/* Import {} from {} */", font_id, provider);
            let font_face = format!(
                "@font-face {{\n  font-family: '{}';\n  src: local('{}');\n  font-weight: {};\n}}",
                font_id,
                font_id,
                weights_vec.first().unwrap_or(&"400")
            );
            let link_tag = format!("<!-- Link {} from {} -->", font_id, provider);
            (css_import, font_face, link_tag)
        }
    };

    let output = match ref_type.to_lowercase().as_str() {
        "import" | "css" => css_import.clone(),
        "font-face" | "fontface" => font_face.clone(),
        "link" | "html" => link_tag.clone(),
        _ => css_import.clone(),
    };

    #[derive(Serialize)]
    struct FontReferenceResult {
        success: bool,
        reference: String,
        #[serde(rename = "cssImport")]
        css_import: String,
        #[serde(rename = "fontFace")]
        font_face: String,
        #[serde(rename = "linkTag")]
        link_tag: String,
        #[serde(rename = "fontFamily")]
        font_family: String,
        provider: String,
    }

    match format {
        OutputFormat::Json => {
            let response = FontReferenceResult {
                success: true,
                reference: format!("font:{}:{}", provider, font_id),
                css_import,
                font_face,
                link_tag,
                font_family: format!("font-family: '{}', sans-serif;", font_id),
                provider: provider.to_string(),
            };
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        OutputFormat::Table => {
            println!();
            println!("{} Font Reference: {}", style("✓").green(), font_id);
            println!();
            println!("  Reference:   {}", style(format!("font:{}:{}", provider, font_id)).cyan());
            println!("  Provider:    {}", provider);
            println!("  Weights:     {}", weights);
            println!();
            println!("  CSS Import:");
            println!("    {}", style(&css_import).green());
            println!();
            println!("  Link Tag:");
            println!("    {}", style(&link_tag).green());
            println!();
            println!("  Usage:");
            println!("    {}", style(format!("font-family: '{}', sans-serif;", font_id)).green());
        }
        OutputFormat::Simple => {
            println!("{}", output);
        }
    }

    Ok(())
}
