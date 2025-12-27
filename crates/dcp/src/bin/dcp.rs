//! DCP CLI tool.
//!
//! Provides commands for running DCP server and converting MCP schemas.

use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "dcp")]
#[command(author, version, about = "Development Context Protocol CLI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Start the DCP server
    Serve {
        /// Host address to bind to
        #[arg(short = 'H', long, default_value = "127.0.0.1")]
        host: String,

        /// Port to listen on
        #[arg(short, long, default_value = "3000")]
        port: u16,

        /// Enable MCP compatibility mode
        #[arg(long, default_value = "true")]
        mcp_compat: bool,

        /// Maximum concurrent sessions
        #[arg(long, default_value = "1000")]
        max_sessions: usize,

        /// Enable metrics collection
        #[arg(long, default_value = "true")]
        metrics: bool,
    },

    /// Convert MCP schema to DCP format
    Convert {
        /// Input MCP schema file (JSON)
        #[arg(short, long)]
        input: PathBuf,

        /// Output DCP schema file (binary)
        #[arg(short, long)]
        output: PathBuf,

        /// Validate output schema
        #[arg(long, default_value = "true")]
        validate: bool,
    },

    /// Show server information
    Info,

    /// Validate a DCP schema file
    Validate {
        /// Schema file to validate
        #[arg(short, long)]
        schema: PathBuf,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Serve {
            host,
            port,
            mcp_compat,
            max_sessions,
            metrics,
        } => {
            println!("Starting DCP server...");
            println!("  Host: {}", host);
            println!("  Port: {}", port);
            println!("  MCP Compatibility: {}", mcp_compat);
            println!("  Max Sessions: {}", max_sessions);
            println!("  Metrics: {}", metrics);
            println!();
            println!("Server would start here (async runtime required)");
            println!("For now, use the library directly in your application.");
        }

        Commands::Convert {
            input,
            output,
            validate,
        } => {
            println!("Converting MCP schema to DCP format...");
            println!("  Input: {}", input.display());
            println!("  Output: {}", output.display());
            println!("  Validate: {}", validate);

            match convert_schema(&input, &output, validate) {
                Ok(()) => println!("Conversion successful!"),
                Err(e) => {
                    eprintln!("Conversion failed: {}", e);
                    std::process::exit(1);
                }
            }
        }

        Commands::Info => {
            println!("DCP - Development Context Protocol");
            println!("Version: {}", env!("CARGO_PKG_VERSION"));
            println!();
            println!("Protocol Features:");
            println!("  - Binary message envelope (8 bytes)");
            println!("  - O(1) tool dispatch via binary trie");
            println!("  - Zero-copy argument passing");
            println!("  - Ed25519 signed tool definitions");
            println!("  - XOR delta state synchronization");
            println!("  - MCP JSON-RPC compatibility layer");
        }

        Commands::Validate { schema } => {
            println!("Validating schema: {}", schema.display());

            match validate_schema(&schema) {
                Ok(()) => println!("Schema is valid!"),
                Err(e) => {
                    eprintln!("Validation failed: {}", e);
                    std::process::exit(1);
                }
            }
        }
    }
}

/// Convert MCP JSON schema to DCP binary format
fn convert_schema(input: &PathBuf, output: &PathBuf, validate: bool) -> Result<(), String> {
    use dcp::cli::convert::{convert_mcp_to_dcp, McpSchema};
    use std::fs;

    // Read input file
    let json_content =
        fs::read_to_string(input).map_err(|e| format!("Failed to read input file: {}", e))?;

    // Parse MCP schema
    let mcp_schema: McpSchema = serde_json::from_str(&json_content)
        .map_err(|e| format!("Failed to parse MCP schema: {}", e))?;

    // Convert to DCP
    let dcp_schema =
        convert_mcp_to_dcp(&mcp_schema).map_err(|e| format!("Conversion error: {}", e))?;

    // Serialize to binary
    let binary_data = dcp_schema.to_bytes();

    // Validate if requested
    if validate {
        let _roundtrip = dcp::cli::convert::DcpSchema::from_bytes(&binary_data)
            .map_err(|e| format!("Validation failed: {}", e))?;
    }

    // Write output file
    fs::write(output, &binary_data).map_err(|e| format!("Failed to write output file: {}", e))?;

    println!("  Input size: {} bytes", json_content.len());
    println!("  Output size: {} bytes", binary_data.len());
    println!(
        "  Compression ratio: {:.1}x",
        json_content.len() as f64 / binary_data.len() as f64
    );

    Ok(())
}

/// Validate a DCP schema file
fn validate_schema(schema_path: &PathBuf) -> Result<(), String> {
    use std::fs;

    let data = fs::read(schema_path).map_err(|e| format!("Failed to read schema file: {}", e))?;

    let schema = dcp::cli::convert::DcpSchema::from_bytes(&data)
        .map_err(|e| format!("Invalid schema: {}", e))?;

    println!("  Name: {}", schema.name);
    println!("  Tool ID: {}", schema.tool_id);
    println!("  Fields: {}", schema.fields.len());
    println!("  Required fields: {}", schema.required_mask.count_ones());

    Ok(())
}
