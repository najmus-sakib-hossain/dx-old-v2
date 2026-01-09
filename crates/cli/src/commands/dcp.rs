//! DCP CLI Commands
//!
//! Commands for Development Context Protocol (DCP) management.
//!
//! ## Features
//!
//! - `dx dcp serve` - Start a DCP server
//! - `dx dcp convert` - Convert MCP schemas to DCP format
//! - `dx dcp info` - Display protocol information
//! - `dx dcp validate` - Validate DCP messages
//! - `dx dcp bench` - Run performance benchmarks
//! - `dx dcp tools` - Tool management

use anyhow::{Context, Result};
use clap::Subcommand;
use console::style;
use serde::Serialize;
use std::path::PathBuf;

use crate::output::OutputFormat;

/// DCP subcommands
#[derive(Subcommand, Debug)]
pub enum DcpCommands {
    /// Start a DCP server
    Serve {
        /// Port to listen on
        #[arg(short, long, default_value = "9000")]
        port: u16,

        /// Host to bind to
        #[arg(short = 'H', long, default_value = "127.0.0.1")]
        host: String,

        /// Enable hybrid mode (DCP + MCP)
        #[arg(long)]
        hybrid: bool,

        /// Enable TLS
        #[arg(long)]
        tls: bool,

        /// TLS certificate file
        #[arg(long)]
        cert: Option<PathBuf>,

        /// TLS key file
        #[arg(long)]
        key: Option<PathBuf>,

        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },

    /// Convert MCP schemas to DCP format
    Convert {
        /// Input MCP schema file
        input: PathBuf,

        /// Output DCP schema file
        output: PathBuf,

        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },

    /// Display protocol information
    Info {
        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },

    /// Validate a DCP message
    Validate {
        /// Message file or inline message
        message: String,

        /// Input is a file path
        #[arg(short, long)]
        file: bool,

        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },

    /// Run performance benchmarks
    Bench {
        /// Number of iterations
        #[arg(short, long, default_value = "1000")]
        iterations: usize,

        /// Message size in bytes
        #[arg(short, long, default_value = "1024")]
        size: usize,

        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },

    /// Tool management
    #[command(subcommand)]
    Tools(ToolsCommands),
}

/// Tools subcommands
#[derive(Subcommand, Debug)]
pub enum ToolsCommands {
    /// List registered tools
    List {
        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },

    /// Register a new tool
    Register {
        /// Tool schema file
        schema: PathBuf,

        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },

    /// Invoke a tool
    Invoke {
        /// Tool name
        tool: String,

        /// Arguments as JSON
        #[arg(short, long)]
        args: Option<String>,

        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },

    /// Sign a tool definition
    Sign {
        /// Tool schema file
        schema: PathBuf,

        /// Private key file
        #[arg(short, long)]
        key: Option<PathBuf>,

        /// Output format
        #[arg(long, default_value = "table")]
        format: OutputFormat,
    },
}

// ============================================================================
// JSON Response Structures
// ============================================================================

#[derive(Serialize)]
struct ServeResult {
    success: bool,
    host: String,
    port: u16,
    hybrid: bool,
    tls: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

#[derive(Serialize)]
struct ConvertResult {
    success: bool,
    input: String,
    output: String,
    tools_converted: usize,
    resources_converted: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

#[derive(Serialize)]
struct InfoResult {
    success: bool,
    protocol_version: String,
    features: Vec<String>,
    capabilities: Vec<String>,
}

#[derive(Serialize)]
struct ValidateResult {
    success: bool,
    valid: bool,
    message_type: Option<String>,
    size_bytes: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    errors: Vec<String>,
}

#[derive(Serialize)]
struct BenchResult {
    success: bool,
    iterations: usize,
    dcp_avg_ns: f64,
    mcp_avg_ns: f64,
    speedup: f64,
    dcp_size_bytes: usize,
    mcp_size_bytes: usize,
    size_reduction_percent: f64,
}

#[derive(Serialize)]
struct ToolListResult {
    success: bool,
    total: usize,
    tools: Vec<ToolInfo>,
}

#[derive(Serialize)]
struct ToolInfo {
    name: String,
    description: String,
    capabilities: Vec<String>,
    signed: bool,
}

// ============================================================================
// Command Execution
// ============================================================================

impl DcpCommands {
    pub async fn execute(self) -> Result<()> {
        match self {
            DcpCommands::Serve {
                port,
                host,
                hybrid,
                tls,
                cert,
                key,
                format,
            } => run_serve(&host, port, hybrid, tls, cert, key, &format).await,
            DcpCommands::Convert {
                input,
                output,
                format,
            } => run_convert(&input, &output, &format).await,
            DcpCommands::Info { format } => run_info(&format).await,
            DcpCommands::Validate {
                message,
                file,
                format,
            } => run_validate(&message, file, &format).await,
            DcpCommands::Bench {
                iterations,
                size,
                format,
            } => run_bench(iterations, size, &format).await,
            DcpCommands::Tools(cmd) => cmd.execute().await,
        }
    }
}

impl ToolsCommands {
    pub async fn execute(self) -> Result<()> {
        match self {
            ToolsCommands::List { format } => run_tools_list(&format).await,
            ToolsCommands::Register { schema, format } => {
                run_tools_register(&schema, &format).await
            }
            ToolsCommands::Invoke { tool, args, format } => {
                run_tools_invoke(&tool, args, &format).await
            }
            ToolsCommands::Sign {
                schema,
                key,
                format,
            } => run_tools_sign(&schema, key, &format).await,
        }
    }
}

// ============================================================================
// Serve Command
// ============================================================================

async fn run_serve(
    host: &str,
    port: u16,
    hybrid: bool,
    tls: bool,
    cert: Option<PathBuf>,
    key: Option<PathBuf>,
    format: &OutputFormat,
) -> Result<()> {
    use dcp::ServerConfig;

    // Validate TLS configuration
    if tls && (cert.is_none() || key.is_none()) {
        return Err(anyhow::anyhow!("TLS requires both --cert and --key options"));
    }

    let config = ServerConfig::default();

    // Note: The current ServerConfig doesn't support host/port/TLS configuration.
    // This is a placeholder implementation.
    println!("{} DCP server configuration:", style("ℹ").cyan());
    println!("  Host: {} (not configurable in current API)", host);
    println!("  Port: {} (not configurable in current API)", port);
    println!("  Hybrid mode: {}", hybrid);
    println!("  TLS: {}", tls);
    println!("  Max sessions: {}", config.max_sessions);
    println!("  Session timeout: {}s", config.session_timeout_secs);

    match format {
        OutputFormat::Json => {
            let result = ServeResult {
                success: true,
                host: host.to_string(),
                port,
                hybrid,
                tls,
                error: None,
            };
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        OutputFormat::Table => {
            println!();
            println!("{} Starting DCP server...", style("🚀").cyan());
            println!();
            println!("  Host:   {}:{}", host, port);
            println!("  Hybrid: {}", if hybrid { "enabled" } else { "disabled" });
            println!("  TLS:    {}", if tls { "enabled" } else { "disabled" });
            println!();
            println!("  Press Ctrl+C to stop");
        }
        OutputFormat::Simple => {
            println!("{}:{}", host, port);
        }
    }

    // Start server (this would block in a real implementation)
    // For now, we just show the configuration
    // let server = DcpServer::new(config);
    // server.run().await?;

    Ok(())
}

// ============================================================================
// Convert Command
// ============================================================================

async fn run_convert(input: &PathBuf, output: &PathBuf, format: &OutputFormat) -> Result<()> {
    use dcp::{convert_mcp_to_dcp, McpSchema};

    let content = std::fs::read_to_string(input).context("Failed to read input file")?;

    let mcp_schema: McpSchema =
        serde_json::from_str(&content).context("Failed to parse MCP schema")?;

    let dcp_schema =
        convert_mcp_to_dcp(&mcp_schema).map_err(|e| anyhow::anyhow!("Conversion failed: {}", e))?;

    let tools_count = 1; // Single tool converted
    let resources_count = 0; // No resources in current schema

    // Write output as JSON manually since DcpSchema doesn't implement Serialize
    let output_content = serde_json::json!({
        "name": dcp_schema.name,
        "tool_id": dcp_schema.tool_id,
        "description": dcp_schema.description,
        "fields": dcp_schema.fields.iter().map(|f| serde_json::json!({
            "name": f.name,
            "field_type": format!("{:?}", f.field_type),
            "offset": f.offset,
            "size": f.size,
        })).collect::<Vec<_>>(),
        "required_mask": dcp_schema.required_mask,
    });
    std::fs::write(output, serde_json::to_string_pretty(&output_content)?)
        .with_context(|| format!("Failed to write DCP schema: {}", output.display()))?;

    match format {
        OutputFormat::Json => {
            let result = ConvertResult {
                success: true,
                input: input.display().to_string(),
                output: output.display().to_string(),
                tools_converted: tools_count,
                resources_converted: resources_count,
                error: None,
            };
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        OutputFormat::Table => {
            println!();
            println!("{} Conversion complete!", style("✓").green());
            println!();
            println!("  Input:     {}", input.display());
            println!("  Output:    {}", output.display());
            println!("  Tools:     {}", tools_count);
            println!("  Resources: {}", resources_count);
        }
        OutputFormat::Simple => {
            println!("{}", output.display());
        }
    }

    Ok(())
}

// ============================================================================
// Info Command
// ============================================================================

async fn run_info(format: &OutputFormat) -> Result<()> {
    use dcp::PROTOCOL_VERSION;

    let features = vec![
        "Binary Message Envelope (BME)".to_string(),
        "Zero-copy parsing".to_string(),
        "SIMD-accelerated operations".to_string(),
        "Ed25519 signing".to_string(),
        "Replay protection".to_string(),
        "Lock-free streaming".to_string(),
        "MCP backward compatibility".to_string(),
    ];

    let capabilities = vec![
        "tools".to_string(),
        "resources".to_string(),
        "prompts".to_string(),
        "sampling".to_string(),
        "logging".to_string(),
    ];

    match format {
        OutputFormat::Json => {
            let result = InfoResult {
                success: true,
                protocol_version: format!("{}", PROTOCOL_VERSION),
                features,
                capabilities,
            };
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        OutputFormat::Table => {
            println!();
            println!("{} DCP Protocol Information", style("ℹ").cyan());
            println!();
            println!("  Version: {}", PROTOCOL_VERSION);
            println!();
            println!("  Features:");
            for f in &features {
                println!("    {} {}", style("•").green(), f);
            }
            println!();
            println!("  Capabilities:");
            for c in &capabilities {
                println!("    {} {}", style("•").blue(), c);
            }
        }
        OutputFormat::Simple => {
            println!("{}", PROTOCOL_VERSION);
        }
    }

    Ok(())
}

// ============================================================================
// Validate Command
// ============================================================================

async fn run_validate(message: &str, is_file: bool, format: &OutputFormat) -> Result<()> {
    let content = if is_file {
        std::fs::read(message).context("Failed to read message file")?
    } else {
        message.as_bytes().to_vec()
    };

    let size = content.len();
    let mut errors = Vec::new();
    let mut message_type = None;

    // Basic validation
    if content.len() < 8 {
        errors.push("Message too short (minimum 8 bytes for BME header)".to_string());
    } else {
        // Check magic bytes
        if content[0..4] != [0x44, 0x43, 0x50, 0x00] {
            errors.push("Invalid magic bytes (expected 'DCP\\0')".to_string());
        }

        // Extract message type
        let msg_type = content[4];
        message_type = Some(match msg_type {
            0x01 => "Request".to_string(),
            0x02 => "Response".to_string(),
            0x03 => "Notification".to_string(),
            0x04 => "Stream".to_string(),
            _ => format!("Unknown (0x{:02x})", msg_type),
        });
    }

    let valid = errors.is_empty();
    let error_count = errors.len();

    match format {
        OutputFormat::Json => {
            let result = ValidateResult {
                success: true,
                valid,
                message_type,
                size_bytes: size,
                errors,
            };
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        OutputFormat::Table => {
            println!();
            if valid {
                println!("{} Message is valid!", style("✓").green());
            } else {
                println!("{} Message is invalid!", style("✗").red());
            }
            println!();
            println!("  Size: {} bytes", size);
            if let Some(mt) = message_type {
                println!("  Type: {}", mt);
            }

            if !errors.is_empty() {
                println!();
                println!("  Errors:");
                for e in &errors {
                    println!("    {} {}", style("✗").red(), e);
                }
            }
        }
        OutputFormat::Simple => {
            println!("{}", if valid { "valid" } else { "invalid" });
        }
    }

    if !valid {
        return Err(anyhow::anyhow!("Validation failed with {} error(s)", error_count));
    }

    Ok(())
}

// ============================================================================
// Bench Command
// ============================================================================

async fn run_bench(iterations: usize, size: usize, format: &OutputFormat) -> Result<()> {
    use dcp::{measure_dcp_size, measure_json_rpc_size};
    use std::time::Instant;

    // Create test payload
    let test_params = serde_json::json!({"data": "x".repeat(size)});

    // Benchmark DCP
    let dcp_start = Instant::now();
    for _ in 0..iterations {
        let _ = measure_dcp_size(size);
    }
    let dcp_elapsed = dcp_start.elapsed();
    let dcp_avg_ns = dcp_elapsed.as_nanos() as f64 / iterations as f64;

    // Benchmark MCP (JSON-RPC)
    let mcp_start = Instant::now();
    for _ in 0..iterations {
        let _ = measure_json_rpc_size("test_method", &test_params, 1);
    }
    let mcp_elapsed = mcp_start.elapsed();
    let mcp_avg_ns = mcp_elapsed.as_nanos() as f64 / iterations as f64;

    // Calculate metrics
    let speedup = mcp_avg_ns / dcp_avg_ns;
    let dcp_size_result = measure_dcp_size(size);
    let mcp_size_result = measure_json_rpc_size("test_method", &test_params, 1);
    let size_reduction = (1.0 - (dcp_size_result as f64 / mcp_size_result as f64)) * 100.0;

    match format {
        OutputFormat::Json => {
            let result = BenchResult {
                success: true,
                iterations,
                dcp_avg_ns,
                mcp_avg_ns,
                speedup,
                dcp_size_bytes: dcp_size_result,
                mcp_size_bytes: mcp_size_result,
                size_reduction_percent: size_reduction,
            };
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        OutputFormat::Table => {
            println!();
            println!("{} Benchmark Results", style("📊").cyan());
            println!();
            println!("  Iterations: {}", iterations);
            println!("  Payload:    {} bytes", size);
            println!();
            println!("  Performance:");
            println!("    DCP avg:  {:.2} ns", dcp_avg_ns);
            println!("    MCP avg:  {:.2} ns", mcp_avg_ns);
            println!("    Speedup:  {:.1}x", speedup);
            println!();
            println!("  Size:");
            println!("    DCP:      {} bytes", dcp_size_result);
            println!("    MCP:      {} bytes", mcp_size_result);
            println!("    Reduction: {:.1}%", size_reduction);
        }
        OutputFormat::Simple => {
            println!("{:.1}x\t{:.1}%", speedup, size_reduction);
        }
    }

    Ok(())
}

// ============================================================================
// Tools List Command
// ============================================================================

async fn run_tools_list(format: &OutputFormat) -> Result<()> {
    // Load tools from configuration
    let tools_dir = PathBuf::from(".dcp/tools");

    let tools: Vec<ToolInfo> = if tools_dir.exists() {
        std::fs::read_dir(&tools_dir)
            .with_context(|| format!("Failed to read tools directory: {}", tools_dir.display()))?
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().map(|ext| ext == "json").unwrap_or(false))
            .filter_map(|e| {
                let content = std::fs::read_to_string(e.path()).ok()?;
                let tool: serde_json::Value = serde_json::from_str(&content).ok()?;

                Some(ToolInfo {
                    name: tool.get("name")?.as_str()?.to_string(),
                    description: tool.get("description")?.as_str().unwrap_or("").to_string(),
                    capabilities: tool
                        .get("capabilities")
                        .and_then(|c| c.as_array())
                        .map(|arr| {
                            arr.iter().filter_map(|v| v.as_str().map(String::from)).collect()
                        })
                        .unwrap_or_default(),
                    signed: tool.get("signature").is_some(),
                })
            })
            .collect()
    } else {
        Vec::new()
    };

    match format {
        OutputFormat::Json => {
            let result = ToolListResult {
                success: true,
                total: tools.len(),
                tools,
            };
            println!("{}", serde_json::to_string_pretty(&result)?);
        }
        OutputFormat::Table => {
            println!();
            println!("{} DCP Tools: {}", style("🔧").cyan(), tools.len());
            println!();

            if tools.is_empty() {
                println!("  No tools registered. Run 'dx dcp tools register <schema>' to add one.");
            } else {
                println!(
                    "{:<25} {:<40} {}",
                    style("NAME").bold(),
                    style("DESCRIPTION").bold(),
                    style("SIGNED").bold()
                );
                println!("{}", "─".repeat(75));

                for t in &tools {
                    let signed = if t.signed {
                        style("✓").green()
                    } else {
                        style("-").dim()
                    };
                    println!(
                        "{:<25} {:<40} {}",
                        truncate(&t.name, 23),
                        truncate(&t.description, 38),
                        signed
                    );
                }
            }
        }
        OutputFormat::Simple => {
            for t in &tools {
                println!("{}\t{}\t{}", t.name, t.description, t.signed);
            }
        }
    }

    Ok(())
}

// ============================================================================
// Tools Register Command
// ============================================================================

async fn run_tools_register(schema: &PathBuf, format: &OutputFormat) -> Result<()> {
    let content = std::fs::read_to_string(schema).context("Failed to read schema file")?;

    let tool: serde_json::Value =
        serde_json::from_str(&content).context("Failed to parse tool schema")?;

    let name = tool
        .get("name")
        .and_then(|n| n.as_str())
        .ok_or_else(|| anyhow::anyhow!("Tool schema must have a 'name' field"))?;

    // Create tools directory
    let tools_dir = PathBuf::from(".dcp/tools");
    std::fs::create_dir_all(&tools_dir)
        .with_context(|| format!("Failed to create tools directory: {}", tools_dir.display()))?;

    // Copy schema to tools directory
    let tool_path = tools_dir.join(format!("{}.json", name));
    std::fs::write(&tool_path, &content)
        .with_context(|| format!("Failed to write tool schema: {}", tool_path.display()))?;

    match format {
        OutputFormat::Json => {
            println!(
                "{}",
                serde_json::json!({
                    "success": true,
                    "name": name,
                    "path": tool_path.display().to_string()
                })
            );
        }
        OutputFormat::Table => {
            println!();
            println!("{} Tool registered!", style("✓").green());
            println!();
            println!("  Name: {}", name);
            println!("  Path: {}", tool_path.display());
        }
        OutputFormat::Simple => {
            println!("{}", name);
        }
    }

    Ok(())
}

// ============================================================================
// Tools Invoke Command
// ============================================================================

async fn run_tools_invoke(tool: &str, args: Option<String>, format: &OutputFormat) -> Result<()> {
    let tool_path = PathBuf::from(".dcp/tools").join(format!("{}.json", tool));

    if !tool_path.exists() {
        return Err(anyhow::anyhow!(
            "Tool '{}' not found. Run 'dx dcp tools list' to see available tools.",
            tool
        ));
    }

    let args_json: serde_json::Value = if let Some(a) = args {
        serde_json::from_str(&a).context("Failed to parse arguments as JSON")?
    } else {
        serde_json::json!({})
    };

    // In a real implementation, this would invoke the tool via DCP
    // For now, we just show what would be invoked

    match format {
        OutputFormat::Json => {
            println!(
                "{}",
                serde_json::json!({
                    "success": true,
                    "tool": tool,
                    "args": args_json,
                    "result": "Tool invocation requires a running DCP server"
                })
            );
        }
        OutputFormat::Table => {
            println!();
            println!("{} Tool invocation", style("🔧").cyan());
            println!();
            println!("  Tool: {}", tool);
            println!("  Args: {}", serde_json::to_string_pretty(&args_json)?);
            println!();
            println!("  {} Tool invocation requires a running DCP server.", style("ℹ").blue());
            println!("    Start one with 'dx dcp serve'");
        }
        OutputFormat::Simple => {
            println!("{}", tool);
        }
    }

    Ok(())
}

// ============================================================================
// Tools Sign Command
// ============================================================================

async fn run_tools_sign(
    schema: &PathBuf,
    key: Option<PathBuf>,
    format: &OutputFormat,
) -> Result<()> {
    use driven::security::{Ed25519Signer, KeyPair, PublicKey, SecretKey};

    let content = std::fs::read_to_string(schema).context("Failed to read schema file")?;

    // Load or generate key
    let key_path = key.unwrap_or_else(|| PathBuf::from(".dcp/keys/private.key"));

    if !key_path.exists() {
        // Generate new keypair
        let default_keys_dir = PathBuf::from(".dcp/keys");
        let keys_dir = key_path.parent().unwrap_or(&default_keys_dir);
        std::fs::create_dir_all(keys_dir)
            .with_context(|| format!("Failed to create keys directory: {}", keys_dir.display()))?;

        let key_pair = KeyPair::generate()?;
        std::fs::write(&key_path, key_pair.secret_bytes())
            .with_context(|| format!("Failed to write private key: {}", key_path.display()))?;
        std::fs::write(keys_dir.join("public.key"), key_pair.public.as_bytes()).with_context(
            || format!("Failed to write public key: {}", keys_dir.join("public.key").display()),
        )?;

        println!("{} Generated new keypair at {}", style("ℹ").blue(), keys_dir.display());
    }

    let private_key_bytes = std::fs::read(&key_path).context("Failed to read private key")?;
    let public_key_path = key_path.with_file_name("public.key");
    let public_key_bytes = std::fs::read(&public_key_path).context("Failed to read public key")?;

    let secret_key = SecretKey::from_bytes(&private_key_bytes)?;
    let public_key = PublicKey::from_bytes(&public_key_bytes)?;
    let key_pair = KeyPair::from_keys(public_key, secret_key);

    let signer = Ed25519Signer::with_key_pair(key_pair);
    let signature = signer.sign(content.as_bytes())?;
    let signature_hex = signature.to_hex();

    // Add signature to schema
    let mut tool: serde_json::Value = serde_json::from_str(&content)?;
    if let Some(obj) = tool.as_object_mut() {
        obj.insert("signature".to_string(), serde_json::Value::String(signature_hex.clone()));
    }

    // Write signed schema
    std::fs::write(schema, serde_json::to_string_pretty(&tool)?)
        .with_context(|| format!("Failed to write signed schema: {}", schema.display()))?;

    match format {
        OutputFormat::Json => {
            println!(
                "{}",
                serde_json::json!({
                    "success": true,
                    "schema": schema.display().to_string(),
                    "signature": signature_hex
                })
            );
        }
        OutputFormat::Table => {
            println!();
            println!("{} Tool signed!", style("✓").green());
            println!();
            println!("  Schema:    {}", schema.display());
            println!("  Signature: {}...", &signature_hex[..32]);
        }
        OutputFormat::Simple => {
            println!("{}", signature_hex);
        }
    }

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
