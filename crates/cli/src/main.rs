//! DX CLI - The Unified Command Line Interface
//!
//! Controls all DX tools and the Forge daemon.

use anyhow::Result;
use clap::{CommandFactory, Parser, Subcommand};
use clap_complete::{generate, Shell};
use std::path::PathBuf;

mod commands;
mod config;
mod constants;
mod daemon_client;
mod dx_dir;
mod logging;
mod output;
mod sample_cache;
mod signal;
mod update;
mod utils;

use commands::{
    branch::BranchCommands, cache::CacheCommands, check::CheckCommands, config::ConfigCommands,
    convert::ConvertCommands, dcp::DcpCommands, doctor::DoctorCommand, driven::DrivenCommands,
    dxm::DxmCommands, dxs::DxsCommands, font::FontCommands, forge::ForgeCommands,
    generate::GenCommands, icon::IconCommands, media::MediaCommands, security::SecurityCommands,
    tokens::TokensCommands, tools::ToolsCommands, www::WwwCommands,
};

// Internal crate imports - crate names with hyphens become underscores in Rust
// dx-www-compiler -> dx_www_compiler, dx-style -> dx_style, dx-serializer -> dx_serializer

#[derive(Parser)]
#[command(name = "dx")]
#[command(about = "The Unified CLI for the DX ecosystem", long_about = None)]
#[command(version)]
struct Cli {
    /// Enable verbose output (debug-level logging)
    #[arg(short, long, global = true)]
    verbose: bool,

    /// Suppress all non-error output
    #[arg(short, long, global = true)]
    quiet: bool,

    /// Generate shell completion script for the specified shell
    #[arg(long, value_name = "SHELL")]
    generate_completion: Option<Shell>,

    /// Check if a newer version of the CLI is available
    #[arg(long)]
    check_update: bool,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Forge daemon control (start, stop, status)
    #[command(subcommand)]
    Forge(ForgeCommands),

    /// Tool management (list, run, enable, disable)
    #[command(subcommand)]
    Tools(ToolsCommands),

    /// Branch control (status, approve, reject)
    #[command(subcommand)]
    Branch(BranchCommands),

    /// Configuration management
    #[command(subcommand)]
    Config(ConfigCommands),

    /// Cache directory management (.dx folder)
    #[command(subcommand)]
    Cache(CacheCommands),

    /// Lint and check code for issues
    #[command(subcommand)]
    Check(CheckCommands),

    /// DX Markdown commands (convert, render, validate, tokens, optimize)
    #[command(subcommand)]
    Dxm(DxmCommands),

    /// DX Serializer commands (convert, tokens, benchmark, validate, format, analyze)
    #[command(subcommand)]
    Dxs(DxsCommands),

    /// Icon commands (search, list, get, component, stats)
    #[command(subcommand)]
    Icon(IconCommands),

    /// Font commands (search, download, list, info, providers, health)
    #[command(subcommand)]
    Font(FontCommands),

    /// Media commands (search, download, providers, tools, process, scrape)
    #[command(subcommand)]
    Media(MediaCommands),

    /// Generator commands (run, list, compile, scaffold, watch, stats, registry)
    #[command(subcommand)]
    Gen(GenCommands),

    /// Driven commands (init, sync, convert, template, analyze, validate, sign, spec, hooks, steering)
    #[command(subcommand)]
    Driven(DrivenCommands),

    /// DCP commands (serve, convert, info, validate, bench, tools)
    #[command(subcommand)]
    Dcp(DcpCommands),

    /// WWW commands (new, component, route, api, build, dev, serve)
    #[command(subcommand)]
    Www(WwwCommands),

    /// Security scanning and vulnerability detection
    #[command(subcommand)]
    Security(SecurityCommands),

    /// Convert files to DX format (JSON, YAML, TOML, CSV, TOON → DX)
    #[command(subcommand)]
    Convert(ConvertCommands),

    /// Token analysis and efficiency metrics
    #[command(subcommand)]
    Tokens(TokensCommands),

    /// System diagnostics and troubleshooting
    Doctor(DoctorCommand),

    /// Create a new DX project
    New {
        /// Project name
        name: String,

        /// Use template (minimal, default, full)
        #[arg(short, long, default_value = "default")]
        template: String,
    },

    /// Build the project
    Build {
        /// Entry point directory
        #[arg(short, long, default_value = "pages")]
        entry: PathBuf,

        /// Output directory
        #[arg(short, long, default_value = "dist")]
        output: PathBuf,

        /// Enable verbose logging
        #[arg(short, long)]
        verbose: bool,

        /// Skip WASM optimization
        #[arg(long)]
        skip_optimize: bool,
    },

    /// Start development mode
    Dev {
        /// Entry point directory
        #[arg(short, long, default_value = "pages")]
        entry: PathBuf,

        /// Port for dev server
        #[arg(short, long, default_value = "3000")]
        port: u16,

        /// Enable verbose logging
        #[arg(short, long)]
        verbose: bool,
    },

    /// Compile styles
    Style {
        /// Input file or directory
        input: PathBuf,

        /// Output file
        output: PathBuf,
    },

    /// Show version information
    Version,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    // Handle shell completion generation first (before any other initialization)
    if let Some(shell) = cli.generate_completion {
        let mut cmd = Cli::command();
        generate(shell, &mut cmd, "dx", &mut std::io::stdout());
        return;
    }

    // Handle update check
    if cli.check_update {
        let checker = update::UpdateChecker::new();
        let result = checker.check().await;
        update::display_update_result(&result);
        return;
    }

    // Initialize logging based on verbose/quiet flags
    if let Err(e) = logging::init(cli.verbose, cli.quiet) {
        eprintln!("Warning: Failed to initialize logging: {}", e);
    }

    // Register signal handlers for graceful shutdown
    if let Err(e) = signal::register_handlers() {
        tracing::warn!("Failed to register signal handlers: {}", e);
    }

    // Require a command if not generating completions
    let command = match cli.command {
        Some(cmd) => cmd,
        None => {
            eprintln!("Error: A subcommand is required. Use --help for usage information.");
            std::process::exit(1);
        }
    };

    let result = run_command(command).await;

    // Handle exit codes centrally
    if let Err(e) = result {
        // Print error message
        eprintln!("{}", e);
        std::process::exit(1);
    }
}

async fn run_command(command: Commands) -> Result<()> {
    match command {
        // New subcommands
        Commands::Forge(cmd) => cmd.execute().await,
        Commands::Tools(cmd) => cmd.execute().await,
        Commands::Branch(cmd) => cmd.execute().await,
        Commands::Config(cmd) => cmd.execute().await,
        Commands::Cache(cmd) => cmd.execute().await,
        Commands::Check(cmd) => cmd.execute().await,
        Commands::Dxm(cmd) => cmd.execute().await,
        Commands::Dxs(cmd) => cmd.execute().await,
        Commands::Icon(cmd) => cmd.execute().await,
        Commands::Font(cmd) => cmd.execute().await,
        Commands::Media(cmd) => cmd.execute().await,
        Commands::Gen(cmd) => cmd.execute().await,
        Commands::Driven(cmd) => cmd.execute().await,
        Commands::Dcp(cmd) => cmd.execute().await,
        Commands::Www(cmd) => cmd.execute().await,
        Commands::Security(cmd) => cmd.execute().await,
        Commands::Convert(cmd) => cmd.execute().await,
        Commands::Tokens(cmd) => cmd.execute().await,
        Commands::Doctor(cmd) => cmd.execute().await,

        // Existing commands
        Commands::New { name, template } => {
            dx_forge::init(&name, &template)?;
            Ok(())
        }
        Commands::Build {
            entry,
            output,
            verbose,
            skip_optimize,
        } => {
            dx_compiler::cmd::build(entry, output, verbose, skip_optimize).await?;
            Ok(())
        }
        Commands::Dev {
            entry,
            port,
            verbose,
        } => {
            dx_compiler::cmd::dev(entry, port, verbose).await?;
            Ok(())
        }
        Commands::Style { input, output } => {
            style::compile(input, output).map_err(|e| anyhow::anyhow!("{}", e))?;
            Ok(())
        }
        Commands::Version => {
            print_version();
            Ok(())
        }
    }
}

fn print_version() {
    use console::style;

    println!();
    println!("  {} {}", style("DX CLI").cyan().bold(), style(env!("CARGO_PKG_VERSION")).dim());
    println!();
    println!("  Components:");
    println!("    Forge:      {}", dx_forge::VERSION);
    println!("    Serializer: {}", env!("CARGO_PKG_VERSION")); // Uses CLI version as serializer is bundled
    println!();
}
