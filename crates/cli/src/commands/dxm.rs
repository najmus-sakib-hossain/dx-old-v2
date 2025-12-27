//! DXM (DX Markdown) Commands
//!
//! Commands for working with DX Markdown files.

use anyhow::{Context, Result};
use clap::Subcommand;
use console::style;
use std::fs;
use std::path::PathBuf;

use dx_markdown::{
    LlmSerializer, HumanSerializer, BinaryBuilder,
    to_markdown, compare_efficiency, auto_parse, detect_format,
    ReferenceGraph, TokenDistribution,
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
}

impl DxmCommands {
    pub async fn execute(self) -> Result<()> {
        match self {
            DxmCommands::Convert { input, output, format } => {
                convert_file(&input, output.as_ref(), &format).await
            }
            DxmCommands::Render { input, output } => {
                render_file(&input, output.as_ref()).await
            }
            DxmCommands::Validate { input, verbose } => {
                validate_file(&input, verbose).await
            }
            DxmCommands::Tokens { input, detailed } => {
                show_tokens(&input, detailed).await
            }
            DxmCommands::Optimize { input, output, min_occurrences } => {
                optimize_file(&input, output.as_ref(), min_occurrences).await
            }
        }
    }
}


/// Convert a file between formats
async fn convert_file(input: &PathBuf, output: Option<&PathBuf>, format: &str) -> Result<()> {
    let content = fs::read(input)
        .with_context(|| format!("Failed to read input file: {}", input.display()))?;

    println!(
        "{} Converting {}...",
        style("⚙").cyan(),
        style(input.display()).cyan()
    );

    // Detect input format and parse
    let doc = auto_parse(&content)
        .with_context(|| "Failed to parse input file")?;

    // Convert to requested format
    let result = match format.to_lowercase().as_str() {
        "llm" => {
            let serializer = LlmSerializer::default();
            serializer.serialize(&doc)
        }
        "human" => {
            let serializer = HumanSerializer::default();
            serializer.serialize(&doc)
        }
        "machine" | "binary" => {
            let bytes = BinaryBuilder::build(&doc);
            // For binary, we need to write bytes directly
            if let Some(out_path) = output {
                fs::write(out_path, &bytes)
                    .with_context(|| format!("Failed to write output: {}", out_path.display()))?;
                println!(
                    "{} Written {} bytes to {}",
                    style("✓").green(),
                    bytes.len(),
                    style(out_path.display()).cyan()
                );
                return Ok(());
            } else {
                return Err(anyhow::anyhow!("Binary format requires --output file"));
            }
        }
        "markdown" | "md" => {
            to_markdown(&doc)
        }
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
        println!(
            "{} Written to {}",
            style("✓").green(),
            style(out_path.display()).cyan()
        );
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

    println!(
        "{} Rendering {}...",
        style("⚙").cyan(),
        style(input.display()).cyan()
    );

    let doc = auto_parse(&content)
        .with_context(|| "Failed to parse input file")?;

    // Generate HTML
    let html = render_to_html(&doc);

    if let Some(out_path) = output {
        fs::write(out_path, &html)
            .with_context(|| format!("Failed to write output: {}", out_path.display()))?;
        println!(
            "{} Rendered to {}",
            style("✓").green(),
            style(out_path.display()).cyan()
        );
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

    println!(
        "{} Validating {}...",
        style("⚙").cyan(),
        style(input.display()).cyan()
    );

    // Detect format
    let format = detect_format(&content);
    if verbose {
        println!("  Detected format: {:?}", format);
    }

    // Try to parse
    match auto_parse(&content) {
        Ok(doc) => {
            println!(
                "{} Valid DXM document",
                style("✓").green()
            );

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
            println!(
                "{} Validation failed",
                style("✗").red()
            );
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
        style("⚙").cyan(),
        style(input.display()).cyan()
    );

    let doc = auto_parse(&content)
        .with_context(|| "Failed to parse input file")?;

    // Get token efficiency comparison
    let efficiency = compare_efficiency(&doc);

    println!();
    println!(
        "  {} Token Comparison",
        style("📊").cyan()
    );
    println!();
    println!(
        "  {:<20} {:>10}",
        style("Format").bold(),
        style("Tokens").bold()
    );
    println!("  {}", "─".repeat(32));
    println!(
        "  {:<20} {:>10}",
        "DXM (LLM format)",
        efficiency.dxm_tokens
    );
    println!(
        "  {:<20} {:>10}",
        "Markdown equivalent",
        efficiency.markdown_tokens
    );
    println!("  {}", "─".repeat(32));

    let savings = efficiency.reduction_percent;
    let savings_style = if savings > 0.0 {
        style(format!("{:.1}%", savings)).green()
    } else {
        style(format!("{:.1}%", savings)).red()
    };

    println!(
        "  {:<20} {:>10}",
        "Token savings",
        savings_style
    );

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

    println!(
        "{} Optimizing {}...",
        style("⚙").cyan(),
        style(input.display()).cyan()
    );

    let mut doc = auto_parse(&content)
        .with_context(|| "Failed to parse input file")?;

    // Auto-generate references for repeated content
    let mut ref_graph = ReferenceGraph::new();
    for (key, value) in &doc.refs {
        ref_graph.define(key.clone(), value.clone());
    }
    ref_graph.auto_generate(&doc);

    // Update document refs
    let new_refs: std::collections::HashMap<String, String> = ref_graph
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();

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
            style("✓").green(),
            style(out_path.display()).cyan(),
            refs_added
        );
    } else {
        println!();
        println!("{}", result);
        println!();
        println!(
            "{} {} references added",
            style("ℹ").blue(),
            refs_added
        );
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
    html.push_str("    .warning { background: #fff3cd; border-left: 4px solid #ffc107; padding: 1rem; }\n");
    html.push_str("    .info { background: #cce5ff; border-left: 4px solid #007bff; padding: 1rem; }\n");
    html.push_str("    .quote { border-left: 4px solid #6c757d; padding-left: 1rem; color: #6c757d; }\n");
    html.push_str("  </style>\n");
    html.push_str("</head>\n<body>\n");

    for node in &doc.nodes {
        html.push_str(&render_node_to_html(node, &doc.refs));
    }

    html.push_str("</body>\n</html>\n");
    html
}

fn render_node_to_html(node: &dx_markdown::DxmNode, refs: &std::collections::HashMap<String, String>) -> String {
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

fn render_inlines_to_html(inlines: &[dx_markdown::InlineNode], refs: &std::collections::HashMap<String, String>) -> String {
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
                let title_attr = title.as_ref()
                    .map(|t| format!(" title=\"{}\"", html_escape(t)))
                    .unwrap_or_default();
                html.push_str(&format!("<a href=\"{}\"{}>{}</a>",
                    html_escape(url),
                    title_attr,
                    render_inlines_to_html(text, refs)
                ));
            }
            InlineNode::Image { alt, url, title } => {
                let title_attr = title.as_ref()
                    .map(|t| format!(" title=\"{}\"", html_escape(t)))
                    .unwrap_or_default();
                html.push_str(&format!("<img src=\"{}\" alt=\"{}\"{}/>",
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
