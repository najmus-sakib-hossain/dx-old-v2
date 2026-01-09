//! DXM (DX Markdown) Commands
//!
//! Commands for working with DX Markdown files, including Git filter integration
//! and the Context Compiler for token-optimized LLM output.

use anyhow::{Context, Result};
use clap::Subcommand;
use console::style;
use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::path::PathBuf;

use dx_markdown::{
    auto_parse, compare_efficiency, detect_format,
    git::{
        bundle_directory, find_repo_root, process_directory, CleanFilter, RepoInitializer,
        SmudgeFilter, SyncManager,
    },
    to_markdown, BenchmarkReporter, BenchmarkRunner, BenchmarkTokenizer, BinaryBuilder,
    CompilerConfig, CompilerMode, DxMarkdown, FileCategory, HumanFormatter, LlmSerializer,
    ReferenceGraph, TokenDistribution, TokenizerType,
};

/// DXM (DX Markdown) commands
#[derive(Subcommand, Debug)]
pub enum DxmCommands {
    /// Convert Markdown to DXM format
    Convert {
        /// Input file (Markdown or DXM)
        input: PathBuf,

        /// Output file (optional, defaults to stdout)
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Output format: llm, human, machine, markdown
        #[arg(short, long, default_value = "llm")]
        format: String,
    },

    /// Render DXM to HTML output
    Render {
        /// Input DXM file
        input: PathBuf,

        /// Output HTML file (optional, defaults to stdout)
        #[arg(short, long)]
        output: Option<PathBuf>,
    },

    /// Validate DXM syntax and report errors
    Validate {
        /// Input file to validate
        input: PathBuf,

        /// Show verbose output
        #[arg(short, long)]
        verbose: bool,
    },

    /// Show token count comparison (DXM vs Markdown)
    Tokens {
        /// Input file
        input: PathBuf,

        /// Show detailed breakdown
        #[arg(short, long)]
        detailed: bool,
    },

    /// Auto-generate references for repeated content
    Optimize {
        /// Input file
        input: PathBuf,

        /// Output file (optional, defaults to stdout)
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Minimum occurrences to create reference
        #[arg(short, long, default_value = "2")]
        min_occurrences: usize,
    },

    // === Git Filter Commands (Holographic Git) ===
    /// Git clean filter: DXM → Markdown (for staging)
    Clean {
        /// Read from file instead of stdin
        #[arg(short, long)]
        input: Option<PathBuf>,
    },

    /// Git smudge filter: Markdown → DXM (for checkout)
    Smudge {
        /// Read from file instead of stdin
        #[arg(short, long)]
        input: Option<PathBuf>,
    },

    /// Initialize DXM support in repository
    Init {
        /// Configure at user level (global)
        #[arg(long)]
        global: bool,

        /// Install pre-commit hooks
        #[arg(long)]
        hooks: bool,
    },

    /// Sync all .dxm files to .md shadows
    Sync {
        /// Specific files to sync (defaults to all .dxm files)
        files: Vec<PathBuf>,
    },

    /// Show DXM configuration status
    Status,

    /// Diagnose configuration issues
    Doctor,

    /// Convert DXM to human-readable text (for git diff)
    TextView {
        /// Input file (defaults to stdin)
        #[arg(short, long)]
        input: Option<PathBuf>,
    },

    // === Context Compiler Commands ===
    /// Compile Markdown to token-optimized output for LLMs
    Compile {
        /// Input file or directory (stdin if omitted)
        input: Option<PathBuf>,

        /// Output file (stdout if omitted)
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Optimization mode: full, code, docs, data, aggressive
        #[arg(short, long, default_value = "full")]
        mode: String,

        /// Tokenizer for counting: cl100k, o200k, p50k
        #[arg(short, long, default_value = "cl100k")]
        tokenizer: String,

        /// Show before/after token counts
        #[arg(long)]
        stats: bool,

        /// Stream processing for large files
        #[arg(long)]
        stream: bool,

        /// Process git repository (all markdown files)
        #[arg(long)]
        git: bool,

        /// Bundle all files into single output
        #[arg(long)]
        bundle: bool,

        /// Keep URLs in links
        #[arg(long)]
        keep_urls: bool,

        /// Disable semantic deduplication (dictionary)
        #[arg(long)]
        no_dictionary: bool,

        /// Keep code blocks as-is (no minification)
        #[arg(long)]
        no_minify_code: bool,

        /// Keep filler phrases
        #[arg(long)]
        keep_filler: bool,

        /// Verbose output
        #[arg(short, long)]
        verbose: bool,
    },

    /// Run multi-tokenizer benchmarks on input files
    Benchmark {
        /// Input file or directory
        input: PathBuf,

        /// Output format: markdown, json, ascii
        #[arg(short, long, default_value = "markdown")]
        output: String,

        /// Specific tokenizers to benchmark (comma-separated)
        /// Options: cl100k, o200k, p50k, claude, gemini, llama, mistral, cohere
        #[arg(short, long)]
        tokenizer: Option<String>,

        /// Output file (stdout if omitted)
        #[arg(short = 'f', long)]
        file: Option<PathBuf>,

        /// Run only OpenAI tokenizers (faster)
        #[arg(long)]
        openai_only: bool,
    },

    /// Generate cache files in .dx/markdown/
    Cache {
        /// Input file or directory
        input: PathBuf,

        /// Force regeneration even if cache exists
        #[arg(short, long)]
        force: bool,
    },
}

impl DxmCommands {
    pub async fn execute(self) -> Result<()> {
        match self {
            DxmCommands::Convert {
                input,
                output,
                format,
            } => convert_file(&input, output.as_ref(), &format).await,
            DxmCommands::Render { input, output } => render_file(&input, output.as_ref()).await,
            DxmCommands::Validate { input, verbose } => validate_file(&input, verbose).await,
            DxmCommands::Tokens { input, detailed } => show_tokens(&input, detailed).await,
            DxmCommands::Optimize {
                input,
                output,
                min_occurrences,
            } => optimize_file(&input, output.as_ref(), min_occurrences).await,
            // Git filter commands
            DxmCommands::Clean { input } => run_clean_filter(input.as_ref()).await,
            DxmCommands::Smudge { input } => run_smudge_filter(input.as_ref()).await,
            DxmCommands::Init { global, hooks } => run_init(global, hooks).await,
            DxmCommands::Sync { files } => run_sync(&files).await,
            DxmCommands::Status => run_status().await,
            DxmCommands::Doctor => run_doctor().await,
            DxmCommands::TextView { input } => run_text_view(input.as_ref()).await,
            // Context Compiler command
            DxmCommands::Compile {
                input,
                output,
                mode,
                tokenizer,
                stats,
                stream,
                git,
                bundle,
                keep_urls,
                no_dictionary,
                no_minify_code,
                keep_filler,
                verbose,
            } => {
                run_compile(
                    input.as_ref(),
                    output.as_ref(),
                    &mode,
                    &tokenizer,
                    stats,
                    stream,
                    git,
                    bundle,
                    keep_urls,
                    no_dictionary,
                    no_minify_code,
                    keep_filler,
                    verbose,
                )
                .await
            }
            // Benchmark command
            DxmCommands::Benchmark {
                input,
                output,
                tokenizer,
                file,
                openai_only,
            } => {
                run_benchmark(&input, &output, tokenizer.as_deref(), file.as_ref(), openai_only)
                    .await
            }
            // Cache command
            DxmCommands::Cache { input, force } => run_cache(&input, force).await,
        }
    }
}

/// Convert a file between formats
async fn convert_file(input: &PathBuf, output: Option<&PathBuf>, format: &str) -> Result<()> {
    let content = fs::read(input)
        .with_context(|| format!("Failed to read input file: {}", input.display()))?;

    println!("{} Converting {}...", style("[*]").cyan(), style(input.display()).cyan());

    // Detect input format and parse
    let doc = auto_parse(&content).with_context(|| "Failed to parse input file")?;

    // Convert to requested format
    let result = match format.to_lowercase().as_str() {
        "llm" => {
            let serializer = LlmSerializer::default();
            serializer.serialize(&doc)
        }
        "human" => {
            let formatter = HumanFormatter::new();
            formatter.format(&doc)
        }
        "machine" | "binary" => {
            let bytes = BinaryBuilder::build(&doc);
            // For binary, we need to write bytes directly
            if let Some(out_path) = output {
                fs::write(out_path, &bytes)
                    .with_context(|| format!("Failed to write output: {}", out_path.display()))?;
                println!(
                    "{} Written {} bytes to {}",
                    style("[OK]").green(),
                    bytes.len(),
                    style(out_path.display()).cyan()
                );
                return Ok(());
            } else {
                return Err(anyhow::anyhow!("Binary format requires --output file"));
            }
        }
        "markdown" | "md" => to_markdown(&doc),
        _ => {
            return Err(anyhow::anyhow!(
                "Unknown format: {}. Use: llm, human, machine, markdown",
                format
            ));
        }
    };

    // Output result
    if let Some(out_path) = output {
        fs::write(out_path, &result)
            .with_context(|| format!("Failed to write output: {}", out_path.display()))?;
        println!("{} Written to {}", style("[OK]").green(), style(out_path.display()).cyan());
    } else {
        println!();
        println!("{}", result);
    }

    Ok(())
}

/// Render DXM to HTML
async fn render_file(input: &PathBuf, output: Option<&PathBuf>) -> Result<()> {
    let content = fs::read(input)
        .with_context(|| format!("Failed to read input file: {}", input.display()))?;

    println!("{} Rendering {}...", style("[*]").cyan(), style(input.display()).cyan());

    let doc = auto_parse(&content).with_context(|| "Failed to parse input file")?;

    // Generate HTML
    let html = render_to_html(&doc);

    if let Some(out_path) = output {
        fs::write(out_path, &html)
            .with_context(|| format!("Failed to write output: {}", out_path.display()))?;
        println!("{} Rendered to {}", style("[OK]").green(), style(out_path.display()).cyan());
    } else {
        println!();
        println!("{}", html);
    }

    Ok(())
}

/// Validate a DXM file
async fn validate_file(input: &PathBuf, verbose: bool) -> Result<()> {
    let content = fs::read(input)
        .with_context(|| format!("Failed to read input file: {}", input.display()))?;

    println!("{} Validating {}...", style("[*]").cyan(), style(input.display()).cyan());

    // Detect format
    let format = detect_format(&content);
    if verbose {
        println!("  Detected format: {:?}", format);
    }

    // Try to parse
    match auto_parse(&content) {
        Ok(doc) => {
            println!("{} Valid DXM document", style("[OK]").green());

            if verbose {
                println!();
                println!("  Document statistics:");
                println!("    Nodes: {}", doc.nodes.len());
                println!("    References: {}", doc.refs.len());
                println!("    Version: {}", doc.meta.version);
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

/// Show token count comparison
async fn show_tokens(input: &PathBuf, detailed: bool) -> Result<()> {
    let content = fs::read(input)
        .with_context(|| format!("Failed to read input file: {}", input.display()))?;

    println!(
        "{} Analyzing tokens in {}...",
        style("[*]").cyan(),
        style(input.display()).cyan()
    );

    let doc = auto_parse(&content).with_context(|| "Failed to parse input file")?;

    // Get token efficiency comparison
    let efficiency = compare_efficiency(&doc);

    println!();
    println!("  {} Token Comparison", style("[#]").cyan());
    println!();
    println!("  {:<20} {:>10}", style("Format").bold(), style("Tokens").bold());
    println!("  {}", "-".repeat(32));
    println!("  {:<20} {:>10}", "DXM (LLM format)", efficiency.dxm_tokens);
    println!("  {:<20} {:>10}", "Markdown equivalent", efficiency.markdown_tokens);
    println!("  {}", "-".repeat(32));

    let savings = efficiency.reduction_percent;
    let savings_style = if savings > 0.0 {
        style(format!("{:.1}%", savings)).green()
    } else {
        style(format!("{:.1}%", savings)).red()
    };

    println!("  {:<20} {:>10}", "Token savings", savings_style);

    if detailed {
        println!();
        println!("  Token distribution:");
        let dist = TokenDistribution::analyze(&doc);
        println!("    Headers:    {}", dist.headers);
        println!("    Paragraphs: {}", dist.paragraphs);
        println!("    Code:       {}", dist.code_blocks);
        println!("    Tables:     {}", dist.tables);
        println!("    Lists:      {}", dist.lists);
        println!("    References: {}", dist.references);
    }

    Ok(())
}

/// Optimize file by auto-generating references
async fn optimize_file(
    input: &PathBuf,
    output: Option<&PathBuf>,
    _min_occurrences: usize,
) -> Result<()> {
    let content = fs::read(input)
        .with_context(|| format!("Failed to read input file: {}", input.display()))?;

    println!("{} Optimizing {}...", style("[*]").cyan(), style(input.display()).cyan());

    let mut doc = auto_parse(&content).with_context(|| "Failed to parse input file")?;

    // Auto-generate references for repeated content
    let mut ref_graph = ReferenceGraph::new();
    for (key, value) in &doc.refs {
        ref_graph.define(key.clone(), value.clone());
    }
    ref_graph.auto_generate(&doc);

    // Update document refs
    let new_refs: std::collections::HashMap<String, String> =
        ref_graph.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();

    let refs_added = new_refs.len() - doc.refs.len();
    doc.refs = new_refs;

    // Serialize with auto-refs enabled
    let mut serializer = LlmSerializer::default();
    serializer.auto_refs = true;
    let result = serializer.serialize(&doc);

    if let Some(out_path) = output {
        fs::write(out_path, &result)
            .with_context(|| format!("Failed to write output: {}", out_path.display()))?;
        println!(
            "{} Optimized to {} ({} references added)",
            style("[OK]").green(),
            style(out_path.display()).cyan(),
            refs_added
        );
    } else {
        println!();
        println!("{}", result);
        println!();
        println!("{} {} references added", style("[i]").blue(), refs_added);
    }

    Ok(())
}

/// Render document to HTML
fn render_to_html(doc: &dx_markdown::DxmDocument) -> String {
    let mut html = String::new();
    html.push_str("<!DOCTYPE html>\n<html>\n<head>\n");
    html.push_str("  <meta charset=\"UTF-8\">\n");
    html.push_str("  <meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\">\n");
    html.push_str("  <title>DXM Document</title>\n");
    html.push_str("  <style>\n");
    html.push_str("    body { font-family: system-ui, sans-serif; max-width: 800px; margin: 0 auto; padding: 2rem; }\n");
    html.push_str("    pre { background: #f5f5f5; padding: 1rem; overflow-x: auto; }\n");
    html.push_str("    code { background: #f5f5f5; padding: 0.2rem 0.4rem; }\n");
    html.push_str("    table { border-collapse: collapse; width: 100%; }\n");
    html.push_str("    th, td { border: 1px solid #ddd; padding: 0.5rem; text-align: left; }\n");
    html.push_str("    th { background: #f5f5f5; }\n");
    html.push_str(
        "    .warning { background: #fff3cd; border-left: 4px solid #ffc107; padding: 1rem; }\n",
    );
    html.push_str(
        "    .info { background: #cce5ff; border-left: 4px solid #007bff; padding: 1rem; }\n",
    );
    html.push_str(
        "    .quote { border-left: 4px solid #6c757d; padding-left: 1rem; color: #6c757d; }\n",
    );
    html.push_str("  </style>\n");
    html.push_str("</head>\n<body>\n");

    for node in &doc.nodes {
        html.push_str(&render_node_to_html(node, &doc.refs));
    }

    html.push_str("</body>\n</html>\n");
    html
}

fn render_node_to_html(
    node: &dx_markdown::DxmNode,
    refs: &std::collections::HashMap<String, String>,
) -> String {
    use dx_markdown::{DxmNode, SemanticBlockType};

    match node {
        DxmNode::Header(h) => {
            let content = render_inlines_to_html(&h.content, refs);
            format!("<h{}>{}</h{}>\n", h.level, content, h.level)
        }
        DxmNode::Paragraph(inlines) => {
            let content = render_inlines_to_html(inlines, refs);
            format!("<p>{}</p>\n", content)
        }
        DxmNode::CodeBlock(cb) => {
            let lang = cb.language.as_deref().unwrap_or("");
            let escaped = html_escape(&cb.content);
            format!("<pre><code class=\"language-{}\">{}</code></pre>\n", lang, escaped)
        }
        DxmNode::Table(t) => {
            let mut html = String::from("<table>\n<thead>\n<tr>\n");
            for col in &t.schema {
                html.push_str(&format!("  <th>{}</th>\n", html_escape(&col.name)));
            }
            html.push_str("</tr>\n</thead>\n<tbody>\n");
            for row in &t.rows {
                html.push_str("<tr>\n");
                for cell in row {
                    let text = match cell {
                        dx_markdown::CellValue::Text(s) => s.clone(),
                        dx_markdown::CellValue::Integer(n) => n.to_string(),
                        dx_markdown::CellValue::Float(n) => n.to_string(),
                        dx_markdown::CellValue::Boolean(b) => b.to_string(),
                        dx_markdown::CellValue::Null => String::new(),
                    };
                    html.push_str(&format!("  <td>{}</td>\n", html_escape(&text)));
                }
                html.push_str("</tr>\n");
            }
            html.push_str("</tbody>\n</table>\n");
            html
        }
        DxmNode::List(list) => {
            let tag = if list.ordered { "ol" } else { "ul" };
            let mut html = format!("<{}>\n", tag);
            for item in &list.items {
                let content = render_inlines_to_html(&item.content, refs);
                html.push_str(&format!("  <li>{}</li>\n", content));
            }
            html.push_str(&format!("</{}>\n", tag));
            html
        }
        DxmNode::SemanticBlock(sb) => {
            let class = match sb.block_type {
                SemanticBlockType::Warning => "warning",
                SemanticBlockType::Info => "info",
                SemanticBlockType::Quote => "quote",
                SemanticBlockType::FAQ => "info",
                SemanticBlockType::Example => "info",
            };
            let content = render_inlines_to_html(&sb.content, refs);
            format!("<div class=\"{}\">{}</div>\n", class, content)
        }
        DxmNode::HorizontalRule => String::from("<hr>\n"),
    }
}

fn render_inlines_to_html(
    inlines: &[dx_markdown::InlineNode],
    refs: &std::collections::HashMap<String, String>,
) -> String {
    use dx_markdown::InlineNode;

    let mut html = String::new();
    for inline in inlines {
        match inline {
            InlineNode::Text(t) => html.push_str(&html_escape(t)),
            InlineNode::Bold(inner) => {
                html.push_str("<strong>");
                html.push_str(&render_inlines_to_html(inner, refs));
                html.push_str("</strong>");
            }
            InlineNode::Italic(inner) => {
                html.push_str("<em>");
                html.push_str(&render_inlines_to_html(inner, refs));
                html.push_str("</em>");
            }
            InlineNode::Strikethrough(inner) => {
                html.push_str("<del>");
                html.push_str(&render_inlines_to_html(inner, refs));
                html.push_str("</del>");
            }
            InlineNode::Code(code) => {
                html.push_str("<code>");
                html.push_str(&html_escape(code));
                html.push_str("</code>");
            }
            InlineNode::Reference(key) => {
                if let Some(value) = refs.get(key) {
                    html.push_str(&html_escape(value));
                } else {
                    html.push_str(&format!("^{}", key));
                }
            }
            InlineNode::Link { text, url, title } => {
                let title_attr = title
                    .as_ref()
                    .map(|t| format!(" title=\"{}\"", html_escape(t)))
                    .unwrap_or_default();
                html.push_str(&format!(
                    "<a href=\"{}\"{}>{}</a>",
                    html_escape(url),
                    title_attr,
                    render_inlines_to_html(text, refs)
                ));
            }
            InlineNode::Image { alt, url, title } => {
                let title_attr = title
                    .as_ref()
                    .map(|t| format!(" title=\"{}\"", html_escape(t)))
                    .unwrap_or_default();
                html.push_str(&format!(
                    "<img src=\"{}\" alt=\"{}\"{}/>",
                    html_escape(url),
                    html_escape(alt),
                    title_attr
                ));
            }
        }
    }
    html
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

// === Git Filter Command Implementations ===

/// Run the clean filter (DXM → Markdown)
async fn run_clean_filter(input: Option<&PathBuf>) -> Result<()> {
    let filter = CleanFilter::new();

    // Read input from file or stdin
    let content = if let Some(path) = input {
        fs::read_to_string(path)
            .with_context(|| format!("Failed to read input file: {}", path.display()))?
    } else {
        let mut buffer = String::new();
        io::stdin().read_to_string(&mut buffer).context("Failed to read from stdin")?;
        buffer
    };

    // Convert DXM to Markdown
    match filter.dxm_to_markdown(&content) {
        Ok(markdown) => {
            // Write to stdout (for git filter)
            io::stdout()
                .write_all(markdown.as_bytes())
                .context("Failed to write to stdout")?;
            Ok(())
        }
        Err(e) => {
            // On error, output error to stderr and exit with non-zero
            eprintln!("Clean filter error: {}", e);
            Err(anyhow::anyhow!("Clean filter failed: {}", e))
        }
    }
}

/// Run the smudge filter (Markdown → DXM)
async fn run_smudge_filter(input: Option<&PathBuf>) -> Result<()> {
    let filter = SmudgeFilter::new();

    // Read input from file or stdin
    let content = if let Some(path) = input {
        fs::read_to_string(path)
            .with_context(|| format!("Failed to read input file: {}", path.display()))?
    } else {
        let mut buffer = String::new();
        io::stdin().read_to_string(&mut buffer).context("Failed to read from stdin")?;
        buffer
    };

    // Convert Markdown to DXM (with graceful degradation)
    match filter.markdown_to_dxm(&content) {
        Ok(dxm) => {
            io::stdout().write_all(dxm.as_bytes()).context("Failed to write to stdout")?;
        }
        Err(e) => {
            // Graceful degradation: pass through original content
            eprintln!("Warning: Smudge filter error (passing through): {}", e);
            io::stdout()
                .write_all(content.as_bytes())
                .context("Failed to write to stdout")?;
        }
    }
    Ok(())
}

/// Initialize DXM support in repository
async fn run_init(global: bool, hooks: bool) -> Result<()> {
    let repo_root = if global {
        // For global config, use current directory as placeholder
        env::current_dir().context("Failed to get current directory")?
    } else {
        // Find repository root
        let cwd = env::current_dir().context("Failed to get current directory")?;
        find_repo_root(&cwd).ok_or_else(|| anyhow::anyhow!("Not in a git repository"))?
    };

    println!(
        "{} Initializing DXM support{}...",
        style("[*]").cyan(),
        if global { " (global)" } else { "" }
    );

    let initializer = RepoInitializer::new(&repo_root).with_global(global).with_hooks(hooks);

    match initializer.init() {
        Ok(result) => {
            println!();
            println!("{} DXM initialized successfully!", style("[OK]").green());
            println!();

            if result.filters_configured {
                println!("  {} Git filters configured", style("[OK]").green());
            }
            if result.gitattributes_updated {
                println!("  {} .gitattributes updated", style("[OK]").green());
            }
            if result.dx_config_created {
                println!("  {} .dx/config created", style("[OK]").green());
            }
            if result.hooks_installed {
                println!("  {} Pre-commit hook installed", style("[OK]").green());
            }

            println!();
            println!("  Usage:");
            println!("    Create .dxm files and commit them normally.");
            println!("    Git will automatically convert to Markdown for storage.");
            println!();

            Ok(())
        }
        Err(e) => {
            println!("{} Initialization failed: {}", style("[ERR]").red(), e);
            Err(anyhow::anyhow!("Initialization failed: {}", e))
        }
    }
}

/// Sync .dxm files to .md shadows
async fn run_sync(files: &[PathBuf]) -> Result<()> {
    let cwd = env::current_dir().context("Failed to get current directory")?;
    let repo_root =
        find_repo_root(&cwd).ok_or_else(|| anyhow::anyhow!("Not in a git repository"))?;

    let manager = SyncManager::new(&repo_root);

    if files.is_empty() {
        // Sync all .dxm files
        println!("{} Syncing all .dxm files...", style("[*]").cyan());

        match manager.sync_all() {
            Ok(synced) => {
                println!();
                println!("{} Synced {} files", style("[OK]").green(), synced.len());
                for path in &synced {
                    println!("  {}", style(path.display()).dim());
                }
                Ok(())
            }
            Err(e) => {
                println!("{} Sync failed: {}", style("[ERR]").red(), e);
                Err(anyhow::anyhow!("Sync failed: {}", e))
            }
        }
    } else {
        // Sync specific files
        println!("{} Syncing {} files...", style("[*]").cyan(), files.len());

        let mut synced = Vec::new();
        let mut errors = Vec::new();

        for file in files {
            match manager.sync_file(file) {
                Ok(md_path) => synced.push(md_path),
                Err(e) => errors.push((file.clone(), e)),
            }
        }

        println!();
        if !synced.is_empty() {
            println!("{} Synced {} files", style("[OK]").green(), synced.len());
            for path in &synced {
                println!("  {}", style(path.display()).dim());
            }
        }

        if !errors.is_empty() {
            println!();
            println!("{} {} files failed:", style("[ERR]").red(), errors.len());
            for (path, err) in &errors {
                println!("  {}: {}", path.display(), err);
            }
            return Err(anyhow::anyhow!("Some files failed to sync"));
        }

        Ok(())
    }
}

/// Show DXM configuration status
async fn run_status() -> Result<()> {
    use std::process::Command;

    println!("{} DXM Configuration Status", style("[#]").cyan());
    println!();

    // Check git filter configuration
    let clean_filter = Command::new("git").args(["config", "--get", "filter.dxm.clean"]).output();

    let smudge_filter = Command::new("git").args(["config", "--get", "filter.dxm.smudge"]).output();

    let diff_textconv = Command::new("git").args(["config", "--get", "diff.dxm.textconv"]).output();

    // Check .gitattributes
    let cwd = env::current_dir().context("Failed to get current directory")?;
    let gitattributes_path = cwd.join(".gitattributes");
    let has_gitattributes = gitattributes_path.exists() && {
        fs::read_to_string(&gitattributes_path)
            .map(|content| content.contains("*.dxm filter=dxm"))
            .unwrap_or(false)
    };

    // Check .dx/config
    let dx_config_path = cwd.join(".dx").join("config");
    let has_dx_config = dx_config_path.exists();

    // Display status
    println!("  Git Filters:");

    if let Ok(output) = clean_filter {
        if output.status.success() {
            let value = String::from_utf8_lossy(&output.stdout).trim().to_string();
            println!("    {} filter.dxm.clean = {}", style("[OK]").green(), value);
        } else {
            println!("    {} filter.dxm.clean not configured", style("[ERR]").red());
        }
    }

    if let Ok(output) = smudge_filter {
        if output.status.success() {
            let value = String::from_utf8_lossy(&output.stdout).trim().to_string();
            println!("    {} filter.dxm.smudge = {}", style("[OK]").green(), value);
        } else {
            println!("    {} filter.dxm.smudge not configured", style("[ERR]").red());
        }
    }

    if let Ok(output) = diff_textconv {
        if output.status.success() {
            let value = String::from_utf8_lossy(&output.stdout).trim().to_string();
            println!("    {} diff.dxm.textconv = {}", style("[OK]").green(), value);
        } else {
            println!("    {} diff.dxm.textconv not configured", style("[ERR]").red());
        }
    }

    println!();
    println!("  Repository Files:");

    if has_gitattributes {
        println!("    {} .gitattributes has DXM rules", style("[OK]").green());
    } else {
        println!("    {} .gitattributes missing DXM rules", style("[ERR]").red());
    }

    if has_dx_config {
        println!("    {} .dx/config exists", style("[OK]").green());
    } else {
        println!("    {} .dx/config not found", style("[ERR]").red());
    }

    println!();
    println!("  Run {} to configure DXM support.", style("dx dxm init").cyan());

    Ok(())
}

/// Diagnose configuration issues
async fn run_doctor() -> Result<()> {
    use std::process::Command;

    println!("{} DXM Doctor - Diagnosing configuration...", style("[?]").cyan());
    println!();

    let mut issues = Vec::new();
    let mut warnings = Vec::new();

    // Check if dx is in PATH
    let dx_in_path = Command::new("which")
        .arg("dx")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
        || Command::new("where")
            .arg("dx")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);

    if !dx_in_path {
        issues.push("dx binary not found in PATH - Git filters won't work");
    }

    // Check git version
    let git_version = Command::new("git").args(["--version"]).output();

    match git_version {
        Ok(output) if output.status.success() => {
            let version = String::from_utf8_lossy(&output.stdout);
            println!("  {} Git: {}", style("[OK]").green(), version.trim());
        }
        _ => {
            issues.push("Git not found or not working");
        }
    }

    // Check if in a git repository
    let cwd = env::current_dir().context("Failed to get current directory")?;
    let repo_root = find_repo_root(&cwd);

    if repo_root.is_none() {
        warnings.push("Not in a git repository");
    } else {
        println!("  {} In git repository", style("[OK]").green());
    }

    // Check filter configuration
    let filter_required = Command::new("git")
        .args(["config", "--get", "filter.dxm.required"])
        .output()
        .map(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).trim() == "true")
        .unwrap_or(false);

    if filter_required {
        warnings.push("filter.dxm.required=true - commits will fail if dx is not installed");
    }

    // Check for .dxm files
    if let Some(root) = &repo_root {
        let has_dxm_files = walkdir_has_dxm(root);
        if has_dxm_files {
            println!("  {} Found .dxm files in repository", style("[OK]").green());
        } else {
            println!("  {} No .dxm files found", style("[i]").blue());
        }
    }

    // Report issues
    println!();
    if issues.is_empty() && warnings.is_empty() {
        println!("{} No issues found!", style("[OK]").green());
    } else {
        if !issues.is_empty() {
            println!("{} Issues:", style("[ERR]").red());
            for issue in &issues {
                println!("  - {}", issue);
            }
        }
        if !warnings.is_empty() {
            println!();
            println!("{} Warnings:", style("[!]").yellow());
            for warning in &warnings {
                println!("  - {}", warning);
            }
        }
    }

    if !issues.is_empty() {
        Err(anyhow::anyhow!("Configuration issues found"))
    } else {
        Ok(())
    }
}

/// Check if directory contains .dxm files (simple check)
fn walkdir_has_dxm(root: &PathBuf) -> bool {
    if let Ok(entries) = fs::read_dir(root) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() && path.extension().map(|e| e == "dxm").unwrap_or(false) {
                return true;
            }
            if path.is_dir() {
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if !name.starts_with('.') && name != "node_modules" && name != "target" {
                    if walkdir_has_dxm(&path) {
                        return true;
                    }
                }
            }
        }
    }
    false
}

/// Convert DXM to human-readable text (for git diff)
async fn run_text_view(input: Option<&PathBuf>) -> Result<()> {
    // Read input from file or stdin
    let content = if let Some(path) = input {
        fs::read(path).with_context(|| format!("Failed to read input file: {}", path.display()))?
    } else {
        let mut buffer = Vec::new();
        io::stdin().read_to_end(&mut buffer).context("Failed to read from stdin")?;
        buffer
    };

    // Parse the document
    let doc = auto_parse(&content).context("Failed to parse DXM document")?;

    // Use human formatter for readable output
    let formatter = HumanFormatter::new();
    let output = formatter.format(&doc);

    // Write to stdout
    io::stdout().write_all(output.as_bytes()).context("Failed to write to stdout")?;

    Ok(())
}

// === Context Compiler Implementation ===

/// Run the context compiler
#[allow(clippy::too_many_arguments)]
async fn run_compile(
    input: Option<&PathBuf>,
    output: Option<&PathBuf>,
    mode: &str,
    tokenizer: &str,
    stats: bool,
    stream: bool,
    git: bool,
    bundle: bool,
    keep_urls: bool,
    no_dictionary: bool,
    no_minify_code: bool,
    keep_filler: bool,
    verbose: bool,
) -> Result<()> {
    // Parse mode
    let compile_mode = match mode.to_lowercase().as_str() {
        "full" => CompilerMode::Full,
        "code" => CompilerMode::Code,
        "docs" => CompilerMode::Docs,
        "data" => CompilerMode::Data,
        "aggressive" => CompilerMode::Aggressive,
        _ => {
            return Err(anyhow::anyhow!(
                "Unknown mode: {}. Use: full, code, docs, data, aggressive",
                mode
            ));
        }
    };

    // Parse tokenizer
    let tokenizer_type = match tokenizer.to_lowercase().as_str() {
        "cl100k" => TokenizerType::Cl100k,
        "o200k" => TokenizerType::O200k,
        "p50k" => TokenizerType::P50k,
        _ => {
            return Err(anyhow::anyhow!(
                "Unknown tokenizer: {}. Use: cl100k, o200k, p50k",
                tokenizer
            ));
        }
    };

    // Build config
    let config = CompilerConfig {
        mode: compile_mode,
        strip_urls: !keep_urls,
        strip_images: true,
        strip_badges: true,
        tables_to_tsv: true,
        dictionary: !no_dictionary,
        minify_code: !no_minify_code,
        collapse_whitespace: true,
        strip_filler: !keep_filler,
        llm_headers: true,
        tokenizer: tokenizer_type,
    };

    if verbose {
        println!("{} Compiler configuration:", style("[*]").cyan());
        println!("  Mode: {:?}", config.mode);
        println!("  Tokenizer: {:?}", config.tokenizer);
        println!("  Strip URLs: {}", config.strip_urls);
        println!("  Dictionary: {}", config.dictionary);
        println!("  Minify code: {}", config.minify_code);
        println!("  Strip filler: {}", config.strip_filler);
        println!();
    }

    // Handle git repository processing
    if git {
        let path = input
            .map(|p| p.clone())
            .unwrap_or_else(|| env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));

        if bundle {
            return run_compile_git_bundle(&path, &config, output, stats, verbose).await;
        } else {
            return run_compile_git_directory(&path, &config, output, stats, verbose).await;
        }
    }

    // Handle streaming mode
    if stream {
        return run_compile_streaming(input, output, &config, stats, verbose).await;
    }

    // Standard single-file compilation
    run_compile_single(input, output, &config, stats, verbose).await
}

/// Compile a single file or stdin
async fn run_compile_single(
    input: Option<&PathBuf>,
    output: Option<&PathBuf>,
    config: &CompilerConfig,
    stats: bool,
    verbose: bool,
) -> Result<()> {
    // Read input
    let content = if let Some(path) = input {
        if verbose {
            println!("{} Reading {}...", style("[*]").cyan(), style(path.display()).cyan());
        }
        fs::read_to_string(path)
            .with_context(|| format!("Failed to read input file: {}", path.display()))?
    } else {
        if verbose {
            println!("{} Reading from stdin...", style("[*]").cyan());
        }
        let mut buffer = String::new();
        io::stdin().read_to_string(&mut buffer).context("Failed to read from stdin")?;
        buffer
    };

    // Create compiler and compile
    let compiler = DxMarkdown::new(config.clone())
        .map_err(|e| anyhow::anyhow!("Failed to create compiler: {}", e))?;

    let result = compiler
        .compile(&content)
        .map_err(|e| anyhow::anyhow!("Compilation failed: {}", e))?;

    // Output result
    if let Some(out_path) = output {
        fs::write(out_path, &result.output)
            .with_context(|| format!("Failed to write output: {}", out_path.display()))?;
        if verbose {
            println!("{} Written to {}", style("[OK]").green(), style(out_path.display()).cyan());
        }
    } else {
        io::stdout()
            .write_all(result.output.as_bytes())
            .context("Failed to write to stdout")?;
    }

    // Show stats if requested
    if stats {
        print_compile_stats(&result.tokens_before, &result.tokens_after, input);
    }

    Ok(())
}

/// Compile using streaming mode
async fn run_compile_streaming(
    input: Option<&PathBuf>,
    output: Option<&PathBuf>,
    config: &CompilerConfig,
    stats: bool,
    verbose: bool,
) -> Result<()> {
    use std::io::BufReader;

    let compiler = DxMarkdown::new(config.clone())
        .map_err(|e| anyhow::anyhow!("Failed to create compiler: {}", e))?;

    let (tokens_before, tokens_after) = if let Some(in_path) = input {
        if verbose {
            println!("{} Streaming {}...", style("[*]").cyan(), style(in_path.display()).cyan());
        }

        let file = fs::File::open(in_path)
            .with_context(|| format!("Failed to open input file: {}", in_path.display()))?;
        let reader = BufReader::new(file);

        if let Some(out_path) = output {
            let mut writer = fs::File::create(out_path)
                .with_context(|| format!("Failed to create output file: {}", out_path.display()))?;
            let result = compiler
                .compile_streaming(reader, &mut writer)
                .map_err(|e| anyhow::anyhow!("Streaming compilation failed: {}", e))?;
            (result.tokens_before, result.tokens_after)
        } else {
            let mut stdout = io::stdout();
            let result = compiler
                .compile_streaming(reader, &mut stdout)
                .map_err(|e| anyhow::anyhow!("Streaming compilation failed: {}", e))?;
            (result.tokens_before, result.tokens_after)
        }
    } else {
        if verbose {
            println!("{} Streaming from stdin...", style("[*]").cyan());
        }

        let stdin = io::stdin();
        let reader = BufReader::new(stdin.lock());

        if let Some(out_path) = output {
            let mut writer = fs::File::create(out_path)
                .with_context(|| format!("Failed to create output file: {}", out_path.display()))?;
            let result = compiler
                .compile_streaming(reader, &mut writer)
                .map_err(|e| anyhow::anyhow!("Streaming compilation failed: {}", e))?;
            (result.tokens_before, result.tokens_after)
        } else {
            let mut stdout = io::stdout();
            let result = compiler
                .compile_streaming(reader, &mut stdout)
                .map_err(|e| anyhow::anyhow!("Streaming compilation failed: {}", e))?;
            (result.tokens_before, result.tokens_after)
        }
    };

    if stats {
        print_compile_stats(&tokens_before, &tokens_after, input);
    }

    Ok(())
}

/// Compile all markdown files in a git repository
async fn run_compile_git_directory(
    path: &PathBuf,
    config: &CompilerConfig,
    output: Option<&PathBuf>,
    stats: bool,
    verbose: bool,
) -> Result<()> {
    if verbose {
        println!(
            "{} Processing directory {}...",
            style("[*]").cyan(),
            style(path.display()).cyan()
        );
    }

    let result = process_directory(path, config)
        .map_err(|e| anyhow::anyhow!("Failed to process directory: {}", e))?;

    // Output each file's result
    if let Some(out_dir) = output {
        fs::create_dir_all(out_dir)
            .with_context(|| format!("Failed to create output directory: {}", out_dir.display()))?;

        for file_result in &result.files {
            let relative = file_result.path.strip_prefix(path).unwrap_or(&file_result.path);
            let out_path = out_dir.join(relative);

            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent)?;
            }

            fs::write(&out_path, &file_result.output)
                .with_context(|| format!("Failed to write: {}", out_path.display()))?;

            if verbose {
                println!(
                    "  {} {} ({:.1}% saved)",
                    style("[OK]").green(),
                    relative.display(),
                    file_result.savings_percent()
                );
            }
        }
    } else {
        // Output to stdout with file headers
        for file_result in &result.files {
            let relative = file_result.path.strip_prefix(path).unwrap_or(&file_result.path);
            println!("\n# FILE: {}\n", relative.display());
            println!("{}", file_result.output);
        }
    }

    if stats {
        println!();
        println!("{} Repository Statistics", style("[#]").cyan());
        println!("  Files processed: {}", result.files.len());
        println!("  Tokens before:   {}", result.total_tokens_before);
        println!("  Tokens after:    {}", result.total_tokens_after);
        println!(
            "  Tokens saved:    {} ({:.1}%)",
            result.tokens_saved(),
            result.savings_percent()
        );
    }

    Ok(())
}

/// Bundle all markdown files into a single output
async fn run_compile_git_bundle(
    path: &PathBuf,
    config: &CompilerConfig,
    output: Option<&PathBuf>,
    stats: bool,
    verbose: bool,
) -> Result<()> {
    if verbose {
        println!("{} Bundling directory {}...", style("[*]").cyan(), style(path.display()).cyan());
    }

    let result = bundle_directory(path, config)
        .map_err(|e| anyhow::anyhow!("Failed to bundle directory: {}", e))?;

    // Output bundled result
    if let Some(out_path) = output {
        fs::write(out_path, &result.output)
            .with_context(|| format!("Failed to write output: {}", out_path.display()))?;
        if verbose {
            println!("{} Bundled to {}", style("[OK]").green(), style(out_path.display()).cyan());
        }
    } else {
        io::stdout()
            .write_all(result.output.as_bytes())
            .context("Failed to write to stdout")?;
    }

    if stats {
        println!();
        println!("{} Bundle Statistics", style("[#]").cyan());
        println!("  Files bundled:   {}", result.file_count);
        println!("  Tokens before:   {}", result.total_tokens_before);
        println!("  Tokens after:    {}", result.total_tokens_after);
        println!(
            "  Tokens saved:    {} ({:.1}%)",
            result.total_tokens_before.saturating_sub(result.total_tokens_after),
            result.savings_percent()
        );
    }

    Ok(())
}

/// Print compilation statistics
fn print_compile_stats(tokens_before: &usize, tokens_after: &usize, input: Option<&PathBuf>) {
    let saved = tokens_before.saturating_sub(*tokens_after);
    let percent = if *tokens_before > 0 {
        (saved as f64 / *tokens_before as f64) * 100.0
    } else {
        0.0
    };

    eprintln!();
    eprintln!("{} Compilation Statistics", style("[#]").cyan());
    if let Some(path) = input {
        eprintln!("  File:          {}", path.display());
    }
    eprintln!("  Tokens before: {}", tokens_before);
    eprintln!("  Tokens after:  {}", tokens_after);

    let savings_style = if percent > 0.0 {
        style(format!("{} ({:.1}%)", saved, percent)).green()
    } else {
        style(format!("{} ({:.1}%)", saved, percent)).yellow()
    };
    eprintln!("  Tokens saved:  {}", savings_style);
}

// === Benchmark Command Implementation ===

/// Run multi-tokenizer benchmarks
async fn run_benchmark(
    input: &PathBuf,
    output_format: &str,
    tokenizer_filter: Option<&str>,
    output_file: Option<&PathBuf>,
    openai_only: bool,
) -> Result<()> {
    println!("{} Running multi-tokenizer benchmark...", style("[#]").cyan());

    // Determine which tokenizers to use
    let tokenizers = if openai_only {
        BenchmarkTokenizer::openai_only()
    } else if let Some(filter) = tokenizer_filter {
        // Parse comma-separated tokenizer list
        filter
            .split(',')
            .filter_map(|s| BenchmarkTokenizer::from_str(s.trim()))
            .collect()
    } else {
        BenchmarkTokenizer::all()
    };

    if tokenizers.is_empty() {
        return Err(anyhow::anyhow!("No valid tokenizers specified"));
    }

    println!(
        "  Tokenizers: {}",
        tokenizers.iter().map(|t| t.short_name()).collect::<Vec<_>>().join(", ")
    );

    // Create benchmark runner
    let runner = BenchmarkRunner::with_tokenizers(tokenizers)
        .map_err(|e| anyhow::anyhow!("Failed to create benchmark runner: {}", e))?;

    // Collect files to benchmark
    let files = collect_benchmark_files(input)?;

    if files.is_empty() {
        return Err(anyhow::anyhow!("No markdown files found in {}", input.display()));
    }

    println!("  Files: {}", files.len());
    println!();

    // Run benchmarks
    let result = runner
        .benchmark_suite(&files)
        .map_err(|e| anyhow::anyhow!("Benchmark failed: {}", e))?;

    // Generate report
    let report = match output_format.to_lowercase().as_str() {
        "json" => BenchmarkReporter::to_json(&result),
        "ascii" => BenchmarkReporter::to_ascii_chart(&result),
        "markdown" | "md" | _ => BenchmarkReporter::to_markdown(&result),
    };

    // Output report
    if let Some(out_path) = output_file {
        fs::write(out_path, &report)
            .with_context(|| format!("Failed to write report: {}", out_path.display()))?;
        println!(
            "{} Report written to {}",
            style("[OK]").green(),
            style(out_path.display()).cyan()
        );
    } else {
        println!("{}", report);
    }

    // Print summary
    println!();
    println!("{} Benchmark Summary", style("[#]").cyan());
    println!("  Files benchmarked: {}", result.file_results.len());

    if let Some(summary) = result.tokenizer_summaries.get(&BenchmarkTokenizer::OpenAiCl100k) {
        println!("  Average savings (cl100k): {:.1}%", summary.average_savings_percent);
    }

    Ok(())
}

/// Collect markdown files for benchmarking
fn collect_benchmark_files(path: &PathBuf) -> Result<Vec<(String, String, FileCategory)>> {
    let mut files = Vec::new();

    if path.is_file() {
        // Single file
        let content = fs::read_to_string(path)
            .with_context(|| format!("Failed to read file: {}", path.display()))?;
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("input.md").to_string();
        let category = detect_file_category(&content);
        files.push((name, content, category));
    } else if path.is_dir() {
        // Directory - find all markdown files
        collect_markdown_files_recursive(path, path, &mut files)?;
    } else {
        return Err(anyhow::anyhow!("Path does not exist: {}", path.display()));
    }

    Ok(files)
}

/// Recursively collect markdown files from a directory
fn collect_markdown_files_recursive(
    root: &PathBuf,
    current: &PathBuf,
    files: &mut Vec<(String, String, FileCategory)>,
) -> Result<()> {
    if let Ok(entries) = fs::read_dir(current) {
        for entry in entries.flatten() {
            let path = entry.path();

            if path.is_dir() {
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                // Skip hidden directories and common non-source directories
                if !name.starts_with('.') && name != "node_modules" && name != "target" {
                    collect_markdown_files_recursive(root, &path, files)?;
                }
            } else if path.is_file() {
                if let Some(ext) = path.extension() {
                    if ext == "md" || ext == "markdown" {
                        if let Ok(content) = fs::read_to_string(&path) {
                            let relative = path.strip_prefix(root).unwrap_or(&path);
                            let name = relative.to_string_lossy().to_string();
                            let category = detect_file_category(&content);
                            files.push((name, content, category));
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

/// Detect the category of a markdown file based on its content
fn detect_file_category(content: &str) -> FileCategory {
    let badge_count = content.matches("[![").count() + content.matches("![").count();
    let table_count = content.matches("|---").count() + content.matches("| ---").count();
    let code_block_count = content.matches("```").count() / 2;
    let total_lines = content.lines().count();

    // Calculate ratios
    let badge_ratio = badge_count as f64 / total_lines.max(1) as f64;
    let table_ratio = table_count as f64 / total_lines.max(1) as f64;
    let code_ratio = code_block_count as f64 / total_lines.max(1) as f64;

    // Determine category based on dominant feature
    if badge_ratio > 0.05 || badge_count >= 3 {
        FileCategory::BadgeHeavy
    } else if table_ratio > 0.02 || table_count >= 3 {
        FileCategory::TableHeavy
    } else if code_ratio > 0.03 || code_block_count >= 5 {
        FileCategory::CodeHeavy
    } else if code_block_count == 0 && table_count == 0 && badge_count == 0 {
        FileCategory::ProseHeavy
    } else {
        FileCategory::Mixed
    }
}

// ============================================================================
// Cache Command Implementation
// ============================================================================

/// Generate cache files in .dx/markdown/
async fn run_cache(input: &PathBuf, force: bool) -> Result<()> {
    let cwd = env::current_dir().context("Failed to get current directory")?;
    let cache_dir = cwd.join(".dx").join("markdown");

    // Ensure cache directory exists
    fs::create_dir_all(&cache_dir)
        .with_context(|| format!("Failed to create cache directory: {}", cache_dir.display()))?;

    println!("{} Generating DXM cache files...", style("[*]").cyan());
    println!("  Cache directory: {}", style(cache_dir.display()).dim());
    println!();

    if input.is_file() {
        generate_dxm_cache_for_file(input, &cache_dir, force).await?;
    } else if input.is_dir() {
        let files = collect_dxm_files(input)?;
        println!("  Found {} .dxm files", files.len());
        println!();

        for file in &files {
            if let Err(e) = generate_dxm_cache_for_file(file, &cache_dir, force).await {
                println!("  {} {}: {}", style("[ERR]").red(), file.display(), e);
            }
        }
    }

    println!();
    println!("{} Cache generation complete!", style("[OK]").green());
    println!();
    println!("  Cache files stored in .dx/markdown/");
    println!("    *.human   - Human-readable format");
    println!("    *.machine - Binary format for runtime");

    Ok(())
}

async fn generate_dxm_cache_for_file(
    input: &PathBuf,
    cache_dir: &PathBuf,
    force: bool,
) -> Result<()> {
    let content =
        fs::read(input).with_context(|| format!("Failed to read: {}", input.display()))?;

    let filename = input.file_name().and_then(|n| n.to_str()).unwrap_or("unknown");

    // Parse the DXM document
    let doc = auto_parse(&content)
        .with_context(|| format!("Failed to parse DXM: {}", input.display()))?;

    // Generate human format cache
    let human_path = cache_dir.join(format!("{}.human", filename));
    if force || !human_path.exists() {
        let formatter = HumanFormatter::new();
        let human_content = formatter.format(&doc);
        fs::write(&human_path, &human_content)
            .with_context(|| format!("Failed to write: {}", human_path.display()))?;
        println!("  {} {} -> {}", style("[OK]").green(), filename, style("human").cyan());
    }

    // Generate machine format cache
    let machine_path = cache_dir.join(format!("{}.machine", filename));
    if force || !machine_path.exists() {
        let machine_content = BinaryBuilder::build(&doc);
        fs::write(&machine_path, &machine_content)
            .with_context(|| format!("Failed to write: {}", machine_path.display()))?;
        println!("  {} {} -> {}", style("[OK]").green(), filename, style("machine").cyan());
    }

    Ok(())
}

fn collect_dxm_files(dir: &PathBuf) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    collect_dxm_files_recursive(dir, &mut files)?;
    Ok(files)
}

fn collect_dxm_files_recursive(dir: &PathBuf, files: &mut Vec<PathBuf>) -> Result<()> {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();

            if path.is_dir() {
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if !name.starts_with('.') && name != "node_modules" && name != "target" {
                    collect_dxm_files_recursive(&path, files)?;
                }
            } else if path.is_file() {
                if let Some(ext) = path.extension() {
                    if ext == "dxm" {
                        files.push(path);
                    }
                }
            }
        }
    }
    Ok(())
}
