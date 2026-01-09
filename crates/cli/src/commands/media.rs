//! Media CLI Commands
//!
//! Commands for searching, downloading, and processing media assets.

use anyhow::{Context, Result};
use clap::Subcommand;
use console::style;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::output::OutputFormat;

/// Media type filter
#[derive(Debug, Clone, clap::ValueEnum)]
pub enum MediaTypeFilter {
    Image,
    Video,
    Audio,
    #[clap(name = "3d")]
    ThreeD,
    Gif,
    Document,
}

impl MediaTypeFilter {
    fn to_dx_media_type(&self) -> dx_media::MediaType {
        match self {
            MediaTypeFilter::Image => dx_media::MediaType::Image,
            MediaTypeFilter::Video => dx_media::MediaType::Video,
            MediaTypeFilter::Audio => dx_media::MediaType::Audio,
            MediaTypeFilter::ThreeD => dx_media::MediaType::Model3D,
            MediaTypeFilter::Gif => dx_media::MediaType::Gif,
            MediaTypeFilter::Document => dx_media::MediaType::Document,
        }
    }
}

/// Media subcommands
#[derive(Subcommand, Debug)]
#[command(after_help = r#"EXAMPLES:
    # Search for images
    dx media search "nature landscape"

    # Search by type
    dx media search "cat" --media-type image

    # Download an asset
    dx media download unsplash:abc123 --output ./images

    # List providers
    dx media providers

    # List processing tools
    dx media tools

    # Process an image
    dx media process resize input.jpg --output output.jpg

    # Scrape media from URL
    dx media scrape https://example.com --media-type image

    # Generate HTML reference
    dx media reference "image.jpg" --alt "Description"

    # Output as JSON
    dx media search "dog" --format json
"#)]
pub enum MediaCommands {
    /// Search for media assets across all providers
    Search {
        /// Search query
        query: String,

        /// Filter by media type
        #[arg(short = 't', long)]
        media_type: Option<MediaTypeFilter>,

        /// Filter by provider name
        #[arg(short, long)]
        provider: Option<String>,

        /// Maximum number of results
        #[arg(short, long, default_value = "20")]
        limit: usize,

        /// Output format
        #[arg(short, long, default_value = "table")]
        format: OutputFormat,
    },

    /// Download a media asset
    Download {
        /// Asset ID (format: provider:id)
        asset_id: String,

        /// Output directory
        #[arg(short, long, default_value = "./downloads")]
        output: PathBuf,
    },

    /// List all available media providers
    Providers {
        /// Output format
        #[arg(short, long, default_value = "table")]
        format: OutputFormat,
    },

    /// List available media processing tools
    Tools {
        /// Filter by media type
        #[arg(short = 't', long)]
        media_type: Option<MediaTypeFilter>,

        /// Output format
        #[arg(short, long, default_value = "table")]
        format: OutputFormat,
    },

    /// Get sample media from each provider
    Samples {
        /// Number of samples per provider
        #[arg(short, long, default_value = "1")]
        count: usize,

        /// Output format (always JSON for samples)
        #[arg(short, long, default_value = "json")]
        format: OutputFormat,
    },

    /// Process media with a specific tool
    Process {
        /// Tool name (e.g., resize, compress, convert)
        tool: String,

        /// Input file
        input: PathBuf,

        /// Output file (optional)
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Additional arguments for the tool
        #[arg(trailing_var_arg = true)]
        args: Vec<String>,
    },

    /// Scrape media from a webpage
    Scrape {
        /// URL to scrape
        url: String,

        /// Filter by media type
        #[arg(short = 't', long)]
        media_type: Option<MediaTypeFilter>,

        /// Maximum depth to follow links
        #[arg(short, long, default_value = "0")]
        depth: usize,

        /// Maximum number of assets to extract
        #[arg(short, long, default_value = "50")]
        limit: usize,

        /// Output format
        #[arg(short, long, default_value = "table")]
        format: OutputFormat,
    },

    /// Generate HTML/JSX reference for a media asset
    Reference {
        /// Asset URL or path
        asset_url: String,

        /// Alt text for the asset
        #[arg(short, long, default_value = "")]
        alt: String,

        /// Reference type (img, video, audio, picture)
        #[arg(short = 't', long, default_value = "img")]
        ref_type: String,

        /// Target framework (html, react, vue)
        #[arg(short = 'F', long, default_value = "html")]
        framework: String,

        /// Output format
        #[arg(short, long, default_value = "simple")]
        format: OutputFormat,
    },
}

// JSON response structures
#[derive(Serialize)]
struct MediaSearchResult {
    success: bool,
    total: usize,
    results: Vec<MediaResult>,
}

#[derive(Serialize)]
struct MediaResult {
    id: String,
    name: String,
    provider: String,
    #[serde(rename = "type")]
    media_type: String,
    #[serde(rename = "thumbnailUrl")]
    thumbnail_url: Option<String>,
    #[serde(rename = "downloadUrl")]
    download_url: Option<String>,
    license: Option<String>,
    width: Option<u32>,
    height: Option<u32>,
}

#[derive(Serialize)]
struct ProviderResult {
    name: String,
    #[serde(rename = "mediaTypes")]
    media_types: Vec<String>,
    available: bool,
}

#[derive(Serialize)]
struct ProvidersListResult {
    success: bool,
    total: usize,
    providers: Vec<ProviderResult>,
}

#[derive(Serialize)]
struct ToolResult {
    name: String,
    description: String,
    category: String,
    #[serde(rename = "inputTypes")]
    input_types: Vec<String>,
    #[serde(rename = "requiredDependency")]
    required_dependency: Option<String>,
}

#[derive(Serialize)]
struct ToolsListResult {
    success: bool,
    total: usize,
    tools: Vec<ToolResult>,
}

#[derive(Serialize, Deserialize)]
struct MediaSample {
    id: String,
    name: String,
    provider: String,
    #[serde(rename = "type")]
    media_type: String,
    #[serde(rename = "thumbnailUrl")]
    thumbnail_url: Option<String>,
    #[serde(rename = "downloadUrl")]
    download_url: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct MediaSamplesResult {
    success: bool,
    samples: Vec<MediaSample>,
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

impl MediaCommands {
    pub async fn execute(self) -> Result<()> {
        match self {
            MediaCommands::Search {
                query,
                media_type,
                provider,
                limit,
                format,
            } => search_media(&query, media_type, provider.as_deref(), limit, &format).await,
            MediaCommands::Download { asset_id, output } => {
                download_media(&asset_id, &output).await
            }
            MediaCommands::Providers { format } => list_providers(&format).await,
            MediaCommands::Tools { media_type, format } => list_tools(media_type, &format).await,
            MediaCommands::Samples { count, format } => get_samples(count, &format).await,
            MediaCommands::Process {
                tool,
                input,
                output,
                args,
            } => process_media(&tool, &input, output.as_ref(), &args).await,
            MediaCommands::Scrape {
                url,
                media_type,
                depth,
                limit,
                format,
            } => scrape_media(&url, media_type, depth, limit, &format).await,
            MediaCommands::Reference {
                asset_url,
                alt,
                ref_type,
                framework,
                format,
            } => generate_reference(&asset_url, &alt, &ref_type, &framework, &format).await,
        }
    }
}

async fn search_media(
    query: &str,
    media_type: Option<MediaTypeFilter>,
    provider: Option<&str>,
    limit: usize,
    format: &OutputFormat,
) -> Result<()> {
    let dx = dx_media::DxMedia::new().context("Failed to initialize media engine")?;

    println!("{} Searching for media...", style("⚙").cyan());

    let mut search_builder = dx.search(query).count(limit);

    if let Some(mt) = media_type {
        search_builder = search_builder.media_type(mt.to_dx_media_type());
    }

    if let Some(p) = provider {
        search_builder = search_builder.provider(p);
    }

    let results = search_builder.execute().await.context("Media search failed")?;

    match format {
        OutputFormat::Json => {
            let json_results: Vec<MediaResult> = results
                .assets
                .iter()
                .map(|asset| MediaResult {
                    id: asset.id.clone(),
                    name: asset.title.clone(),
                    provider: asset.provider.clone(),
                    media_type: format!("{:?}", asset.media_type).to_lowercase(),
                    thumbnail_url: asset.preview_url.clone(),
                    download_url: Some(asset.download_url.clone()),
                    license: Some(format!("{:?}", asset.license)),
                    width: asset.width,
                    height: asset.height,
                })
                .collect();

            let response = MediaSearchResult {
                success: true,
                total: results.total_count,
                results: json_results,
            };
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        OutputFormat::Table => {
            println!();
            println!(
                "{} Found {} media assets matching \"{}\"",
                style("🔍").cyan(),
                results.assets.len(),
                query
            );
            println!();
            println!(
                "{:<30} {:<15} {:<10} {:<15}",
                style("NAME").bold(),
                style("PROVIDER").bold(),
                style("TYPE").bold(),
                style("SIZE").bold()
            );
            println!("{}", "─".repeat(72));

            for asset in results.assets.iter().take(limit) {
                let name = truncate(&asset.title, 28);
                let size = match (asset.width, asset.height) {
                    (Some(w), Some(h)) => format!("{}x{}", w, h),
                    _ => "-".to_string(),
                };
                println!(
                    "{:<30} {:<15} {:<10} {:<15}",
                    name,
                    truncate(&asset.provider, 13),
                    format!("{:?}", asset.media_type).to_lowercase(),
                    size
                );
            }
        }
        OutputFormat::Simple => {
            for asset in &results.assets {
                println!(
                    "{}:{}\t{}\t{:?}",
                    asset.provider, asset.id, asset.title, asset.media_type
                );
            }
        }
    }

    Ok(())
}

async fn download_media(asset_id: &str, output: &PathBuf) -> Result<()> {
    let dx = dx_media::DxMedia::new().context("Failed to initialize media engine")?;

    println!("{} Downloading asset: {}", style("⬇").cyan(), asset_id);

    // Parse asset_id (format: provider:id)
    let parts: Vec<&str> = asset_id.splitn(2, ':').collect();
    if parts.len() != 2 {
        println!("{} Invalid asset ID format. Use: provider:id", style("✗").red());
        return Err(anyhow::anyhow!("Invalid asset ID format. Use: provider:id"));
    }

    let (provider, id) = (parts[0], parts[1]);

    // Search for the specific asset
    let results = dx
        .search(id)
        .provider(provider)
        .count(1)
        .execute()
        .await
        .context("Failed to find asset")?;

    if let Some(asset) = results.assets.first() {
        std::fs::create_dir_all(output)
            .with_context(|| format!("Failed to create output directory: {}", output.display()))?;
        let path = dx.download_to(asset, output).await.context("Download failed")?;
        println!("{} Downloaded to: {}", style("✓").green(), path.display());
    } else {
        println!("{} Asset not found: {}", style("✗").red(), asset_id);
        return Err(anyhow::anyhow!("Asset not found: {}", asset_id));
    }

    Ok(())
}

async fn list_providers(format: &OutputFormat) -> Result<()> {
    let dx = dx_media::DxMedia::new().context("Failed to initialize media engine")?;

    let all_providers = dx.all_providers();
    let available_providers: std::collections::HashSet<_> =
        dx.available_providers().into_iter().collect();

    match format {
        OutputFormat::Json => {
            let json_providers: Vec<ProviderResult> = all_providers
                .iter()
                .map(|name| {
                    ProviderResult {
                        name: name.clone(),
                        media_types: vec!["image".to_string()], // Most providers support images
                        available: available_providers.contains(name),
                    }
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
            println!(
                "{} {} media providers ({} available)",
                style("📦").cyan(),
                all_providers.len(),
                available_providers.len()
            );
            println!();
            println!("{:<20} {:<10}", style("PROVIDER").bold(), style("STATUS").bold());
            println!("{}", "─".repeat(32));

            for name in &all_providers {
                let status = if available_providers.contains(name) {
                    style("✓ Available").green()
                } else {
                    style("○ Unavailable").dim()
                };
                println!("{:<20} {}", name, status);
            }
        }
        OutputFormat::Simple => {
            for name in &all_providers {
                let status = if available_providers.contains(name) {
                    "available"
                } else {
                    "unavailable"
                };
                println!("{}\t{}", name, status);
            }
        }
    }

    Ok(())
}

async fn list_tools(media_type: Option<MediaTypeFilter>, format: &OutputFormat) -> Result<()> {
    // Define available tools
    let all_tools = vec![
        // Image tools
        (
            "resize",
            "Resize images to specified dimensions",
            "image",
            vec!["image"],
            Some("ImageMagick"),
        ),
        (
            "compress",
            "Compress images to reduce file size",
            "image",
            vec!["image"],
            Some("ImageMagick"),
        ),
        (
            "convert",
            "Convert between image formats",
            "image",
            vec!["image"],
            Some("ImageMagick"),
        ),
        (
            "favicon",
            "Generate favicon set from image",
            "image",
            vec!["image"],
            Some("ImageMagick"),
        ),
        (
            "watermark",
            "Add watermark to images",
            "image",
            vec!["image"],
            Some("ImageMagick"),
        ),
        (
            "crop",
            "Crop images to specified region",
            "image",
            vec!["image"],
            Some("ImageMagick"),
        ),
        (
            "rotate",
            "Rotate images by specified angle",
            "image",
            vec!["image"],
            Some("ImageMagick"),
        ),
        (
            "optimize",
            "Optimize images for web",
            "image",
            vec!["image"],
            Some("ImageMagick"),
        ),
        // Video tools
        (
            "transcode",
            "Convert video to different format",
            "video",
            vec!["video"],
            Some("FFmpeg"),
        ),
        (
            "thumbnail",
            "Extract thumbnail from video",
            "video",
            vec!["video"],
            Some("FFmpeg"),
        ),
        (
            "trim",
            "Trim video to specified duration",
            "video",
            vec!["video"],
            Some("FFmpeg"),
        ),
        ("gif", "Create GIF from video", "video", vec!["video"], Some("FFmpeg")),
        (
            "extract-audio",
            "Extract audio track from video",
            "video",
            vec!["video"],
            Some("FFmpeg"),
        ),
        (
            "compress-video",
            "Compress video to reduce file size",
            "video",
            vec!["video"],
            Some("FFmpeg"),
        ),
        // Audio tools
        (
            "convert-audio",
            "Convert between audio formats",
            "audio",
            vec!["audio"],
            Some("FFmpeg"),
        ),
        ("normalize", "Normalize audio levels", "audio", vec!["audio"], Some("FFmpeg")),
        (
            "trim-audio",
            "Trim audio to specified duration",
            "audio",
            vec!["audio"],
            Some("FFmpeg"),
        ),
        (
            "waveform",
            "Generate waveform visualization",
            "audio",
            vec!["audio"],
            Some("FFmpeg"),
        ),
        // Document tools
        (
            "pdf-compress",
            "Compress PDF files",
            "document",
            vec!["document"],
            Some("Ghostscript"),
        ),
        (
            "pdf-extract",
            "Extract images from PDF",
            "document",
            vec!["document"],
            Some("Ghostscript"),
        ),
        (
            "pdf-to-image",
            "Convert PDF pages to images",
            "document",
            vec!["document"],
            Some("Ghostscript"),
        ),
    ];

    let filter_category = media_type.as_ref().map(|mt| match mt {
        MediaTypeFilter::Image => "image",
        MediaTypeFilter::Video => "video",
        MediaTypeFilter::Audio => "audio",
        MediaTypeFilter::Document => "document",
        _ => "image",
    });

    let filtered_tools: Vec<_> = all_tools
        .iter()
        .filter(|(_, _, category, _, _)| filter_category.map(|fc| *category == fc).unwrap_or(true))
        .collect();

    match format {
        OutputFormat::Json => {
            let json_tools: Vec<ToolResult> = filtered_tools
                .iter()
                .map(|(name, desc, category, input_types, dep)| ToolResult {
                    name: name.to_string(),
                    description: desc.to_string(),
                    category: category.to_string(),
                    input_types: input_types.iter().map(|s| s.to_string()).collect(),
                    required_dependency: dep.map(|s| s.to_string()),
                })
                .collect();

            let response = ToolsListResult {
                success: true,
                total: json_tools.len(),
                tools: json_tools,
            };
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        OutputFormat::Table => {
            println!();
            println!(
                "{} {} media processing tools available",
                style("🔧").cyan(),
                filtered_tools.len()
            );
            println!();
            println!(
                "{:<20} {:<10} {:<15} {}",
                style("TOOL").bold(),
                style("CATEGORY").bold(),
                style("REQUIRES").bold(),
                style("DESCRIPTION").bold()
            );
            println!("{}", "─".repeat(80));

            for (name, desc, category, _, dep) in &filtered_tools {
                let dep_str = dep.unwrap_or("-");
                println!("{:<20} {:<10} {:<15} {}", name, category, dep_str, truncate(desc, 35));
            }
        }
        OutputFormat::Simple => {
            for (name, _, category, _, _) in &filtered_tools {
                println!("{}\t{}", name, category);
            }
        }
    }

    Ok(())
}

async fn get_samples(_count: usize, format: &OutputFormat) -> Result<()> {
    use crate::sample_cache::{cache_keys, SampleCache};

    // Try to get cached samples first
    let cache = SampleCache::new().ok();
    if let Some(ref c) = cache {
        if let Some(cached) = c.get::<MediaSamplesResult>(cache_keys::MEDIA_SAMPLES) {
            // Return cached data
            match format {
                OutputFormat::Json | OutputFormat::Table | OutputFormat::Simple => {
                    println!("{}", serde_json::to_string_pretty(&cached)?);
                }
            }
            return Ok(());
        }
    }

    let dx = dx_media::DxMedia::new().context("Failed to initialize media engine")?;

    println!("{} Generating samples...", style("⚙").cyan());

    // Search for sample images from available providers - handle failures gracefully
    let results = match dx
        .search("nature landscape")
        .media_type(dx_media::MediaType::Image)
        .count(20)
        .execute()
        .await
    {
        Ok(r) => r,
        Err(e) => {
            // If search fails, return empty samples
            let response = MediaSamplesResult {
                success: true,
                samples: Vec::new(),
                generated_at: chrono::Utc::now().to_rfc3339(),
            };
            eprintln!("Warning: Failed to fetch media samples: {}", e);
            match format {
                OutputFormat::Json | OutputFormat::Table | OutputFormat::Simple => {
                    println!("{}", serde_json::to_string_pretty(&response)?);
                }
            }
            return Ok(());
        }
    };

    // Group by provider
    let mut samples = Vec::new();
    let mut seen_providers = std::collections::HashSet::new();

    for asset in results.assets {
        if !seen_providers.contains(&asset.provider) {
            seen_providers.insert(asset.provider.clone());
            samples.push(MediaSample {
                id: format!("{}:{}", asset.provider, asset.id),
                name: asset.title.clone(),
                provider: asset.provider,
                media_type: format!("{:?}", asset.media_type).to_lowercase(),
                thumbnail_url: asset.preview_url,
                download_url: Some(asset.download_url),
            });
        }
    }

    let response = MediaSamplesResult {
        success: true,
        samples,
        generated_at: chrono::Utc::now().to_rfc3339(),
    };

    // Cache the results
    if let Some(ref c) = cache {
        let _ = c.set(cache_keys::MEDIA_SAMPLES, &response);
    }

    match format {
        OutputFormat::Json | OutputFormat::Table | OutputFormat::Simple => {
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
    }

    Ok(())
}

async fn process_media(
    tool: &str,
    input: &PathBuf,
    output: Option<&PathBuf>,
    _args: &[String],
) -> Result<()> {
    // Check if input file exists
    if !input.exists() {
        println!("{} Input file not found: {}", style("✗").red(), input.display());
        return Err(anyhow::anyhow!("Input file not found: {}", input.display()));
    }

    println!("{} Processing with tool: {}", style("⚙").cyan(), tool);

    // Check for required dependencies
    // First, find the dependency info for this tool to get the install hint
    let dep_info = dx_media::find_dependency_for_tool(tool);
    if dx_media::check_tool_dependency(tool).is_err() {
        let hint = dep_info.map(|d| d.install_hint.to_string());
        let error = ErrorResponse {
            error: format!("Missing dependency for tool '{}'", tool),
            code: "MISSING_DEP".to_string(),
            hint: hint.clone(),
        };
        println!("{}", serde_json::to_string_pretty(&error)?);
        return Err(anyhow::anyhow!(
            "Missing dependency for tool '{}'. {}",
            tool,
            hint.unwrap_or_default()
        ));
    }

    // Determine output path
    let output_path = output.cloned().unwrap_or_else(|| {
        let stem = input.file_stem().unwrap_or_default().to_string_lossy();
        let ext = input.extension().unwrap_or_default().to_string_lossy();
        input.with_file_name(format!("{}_processed.{}", stem, ext))
    });

    // Note: The media tools API requires specific options structs for each operation.
    // This CLI command is a placeholder - in a real implementation, you would need
    // to parse additional arguments for each tool type.
    println!(
        "{} Tool '{}' is not yet fully implemented in the CLI.",
        style("!").yellow(),
        tool
    );
    println!("  Input: {}", input.display());
    println!("  Output: {}", output_path.display());
    println!();
    println!("  Available tools require specific options:");
    println!("    - Image: convert, resize, compress (use dx-media library directly)");
    println!("    - Video: transcode, thumbnail, trim (use dx-media library directly)");
    println!("    - Audio: convert, normalize, trim (use dx-media library directly)");
    println!("    - Document: compress_pdf, split_pdf (use dx-media library directly)");

    Ok(())
}

async fn scrape_media(
    url: &str,
    media_type: Option<MediaTypeFilter>,
    depth: usize,
    limit: usize,
    format: &OutputFormat,
) -> Result<()> {
    println!("{} Scraping media from: {}", style("🔍").cyan(), url);

    let scraper = dx_media::Scraper::new().context("Failed to initialize scraper")?;

    let media_types = media_type
        .map(|mt| vec![mt.to_dx_media_type()])
        .unwrap_or_else(|| vec![dx_media::MediaType::Image]);

    let options = dx_media::ScrapeOptions {
        max_depth: depth,
        pattern: None,
        media_types,
        max_assets: limit,
    };

    let results = scraper.scrape(url, &options).await.context("Scraping failed")?;

    match format {
        OutputFormat::Json => {
            let json_results: Vec<MediaResult> = results
                .assets
                .iter()
                .map(|asset| MediaResult {
                    id: asset.id.clone(),
                    name: asset.title.clone(),
                    provider: "scraper".to_string(),
                    media_type: format!("{:?}", asset.media_type).to_lowercase(),
                    thumbnail_url: asset.preview_url.clone(),
                    download_url: Some(asset.download_url.clone()),
                    license: None,
                    width: asset.width,
                    height: asset.height,
                })
                .collect();

            let response = MediaSearchResult {
                success: true,
                total: json_results.len(),
                results: json_results,
            };
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        OutputFormat::Table => {
            println!();
            println!("{} Found {} media assets", style("✓").green(), results.assets.len());
            println!();
            println!(
                "{:<50} {:<10} {:<15}",
                style("URL").bold(),
                style("TYPE").bold(),
                style("SIZE").bold()
            );
            println!("{}", "─".repeat(77));

            for asset in &results.assets {
                let size = match (asset.width, asset.height) {
                    (Some(w), Some(h)) => format!("{}x{}", w, h),
                    _ => "-".to_string(),
                };
                println!(
                    "{:<50} {:<10} {:<15}",
                    truncate(&asset.download_url, 48),
                    format!("{:?}", asset.media_type).to_lowercase(),
                    size
                );
            }
        }
        OutputFormat::Simple => {
            for asset in &results.assets {
                println!("{}\t{:?}", asset.download_url, asset.media_type);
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

/// Generate HTML/JSX reference for a media asset
async fn generate_reference(
    asset_url: &str,
    alt: &str,
    ref_type: &str,
    framework: &str,
    format: &OutputFormat,
) -> Result<()> {
    let alt_text = if alt.is_empty() { "Media asset" } else { alt };

    // Generate reference based on type and framework
    let (html_ref, jsx_ref, vue_ref) = match ref_type.to_lowercase().as_str() {
        "img" | "image" => {
            let html =
                format!("<img src=\"{}\" alt=\"{}\" loading=\"lazy\" />", asset_url, alt_text);
            let jsx =
                format!("<img src={{\"{}\"}} alt=\"{}\" loading=\"lazy\" />", asset_url, alt_text);
            let vue =
                format!("<img :src=\"'{}'\" alt=\"{}\" loading=\"lazy\" />", asset_url, alt_text);
            (html, jsx, vue)
        }
        "video" => {
            let html = format!(
                "<video src=\"{}\" controls>\n  Your browser does not support the video tag.\n</video>",
                asset_url
            );
            let jsx = format!(
                "<video src={{\"{}\"}} controls>\n  Your browser does not support the video tag.\n</video>",
                asset_url
            );
            let vue = format!(
                "<video :src=\"'{}'\" controls>\n  Your browser does not support the video tag.\n</video>",
                asset_url
            );
            (html, jsx, vue)
        }
        "audio" => {
            let html = format!(
                "<audio src=\"{}\" controls>\n  Your browser does not support the audio tag.\n</audio>",
                asset_url
            );
            let jsx = format!(
                "<audio src={{\"{}\"}} controls>\n  Your browser does not support the audio tag.\n</audio>",
                asset_url
            );
            let vue = format!(
                "<audio :src=\"'{}'\" controls>\n  Your browser does not support the audio tag.\n</audio>",
                asset_url
            );
            (html, jsx, vue)
        }
        "picture" => {
            let html = format!(
                "<picture>\n  <source srcset=\"{}\" type=\"image/webp\" />\n  <img src=\"{}\" alt=\"{}\" loading=\"lazy\" />\n</picture>",
                asset_url, asset_url, alt_text
            );
            let jsx = format!(
                "<picture>\n  <source srcSet={{\"{}\"}} type=\"image/webp\" />\n  <img src={{\"{}\"}} alt=\"{}\" loading=\"lazy\" />\n</picture>",
                asset_url, asset_url, alt_text
            );
            let vue = format!(
                "<picture>\n  <source :srcset=\"'{}'\" type=\"image/webp\" />\n  <img :src=\"'{}'\" alt=\"{}\" loading=\"lazy\" />\n</picture>",
                asset_url, asset_url, alt_text
            );
            (html, jsx, vue)
        }
        _ => {
            // Default to img
            let html =
                format!("<img src=\"{}\" alt=\"{}\" loading=\"lazy\" />", asset_url, alt_text);
            let jsx =
                format!("<img src={{\"{}\"}} alt=\"{}\" loading=\"lazy\" />", asset_url, alt_text);
            let vue =
                format!("<img :src=\"'{}'\" alt=\"{}\" loading=\"lazy\" />", asset_url, alt_text);
            (html, jsx, vue)
        }
    };

    let output = match framework.to_lowercase().as_str() {
        "react" | "jsx" => jsx_ref.clone(),
        "vue" => vue_ref.clone(),
        _ => html_ref.clone(),
    };

    #[derive(Serialize)]
    struct MediaReferenceResult {
        success: bool,
        reference: String,
        html: String,
        jsx: String,
        vue: String,
        #[serde(rename = "assetUrl")]
        asset_url: String,
        #[serde(rename = "refType")]
        ref_type: String,
    }

    match format {
        OutputFormat::Json => {
            let response = MediaReferenceResult {
                success: true,
                reference: format!("media:url:{}", asset_url),
                html: html_ref,
                jsx: jsx_ref,
                vue: vue_ref,
                asset_url: asset_url.to_string(),
                ref_type: ref_type.to_string(),
            };
            println!("{}", serde_json::to_string_pretty(&response)?);
        }
        OutputFormat::Table => {
            println!();
            println!("{} Media Reference", style("✓").green());
            println!();
            println!("  URL:       {}", style(asset_url).cyan());
            println!("  Type:      {}", ref_type);
            println!("  Framework: {}", framework);
            println!();
            println!("  HTML:");
            println!("    {}", style(&html_ref).green());
            println!();
            println!("  JSX (React):");
            println!("    {}", style(&jsx_ref).green());
            println!();
            println!("  Vue:");
            println!("    {}", style(&vue_ref).green());
        }
        OutputFormat::Simple => {
            println!("{}", output);
        }
    }

    Ok(())
}
