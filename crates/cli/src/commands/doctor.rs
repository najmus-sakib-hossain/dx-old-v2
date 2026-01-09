//! Doctor Command - System Diagnostics
//!
//! Provides diagnostic information for troubleshooting issues.
//! Shows system info, daemon status, configuration, and runs health checks.

use anyhow::Result;
use clap::Args;
use console::style;
use std::path::PathBuf;

use crate::config::DxConfig;
use crate::daemon_client::DaemonClient;

/// Doctor command for system diagnostics
#[derive(Args, Debug)]
pub struct DoctorCommand {
    /// Output as JSON
    #[arg(short, long)]
    json: bool,
}

impl DoctorCommand {
    /// Execute the doctor command
    pub async fn execute(&self) -> Result<()> {
        if self.json {
            self.execute_json().await
        } else {
            self.execute_pretty().await
        }
    }

    /// Execute with pretty console output
    async fn execute_pretty(&self) -> Result<()> {
        println!();
        println!("{}", style("DX CLI Diagnostics").cyan().bold());
        println!();

        // System info
        self.print_system_info();

        // Daemon status
        self.print_daemon_status();

        // Configuration
        self.print_config_info();

        // Diagnostic checks
        self.print_diagnostic_checks();

        Ok(())
    }

    /// Print system information
    fn print_system_info(&self) {
        println!("{}:", style("System").bold());
        println!("  CLI Version:  {}", env!("CARGO_PKG_VERSION"));
        println!("  OS:           {}", std::env::consts::OS);
        println!("  Architecture: {}", std::env::consts::ARCH);
        println!();
    }

    /// Print daemon status
    fn print_daemon_status(&self) {
        println!("{}:", style("Daemon").bold());
        
        if DaemonClient::is_daemon_running() {
            println!("  Status:   {}", style("Running").green());
            
            // Try to get more details
            if let Ok(mut client) = DaemonClient::connect() {
                if let Ok(status) = client.get_status() {
                    println!("  Uptime:   {}s", status.uptime_seconds);
                    println!("  State:    {}", status.state);
                }
            }
        } else {
            println!("  Status:   {}", style("Stopped").yellow());
            println!("  {}",  style("Run 'dx forge start' to start the daemon").dim());
        }
        println!();
    }

    /// Print configuration information
    fn print_config_info(&self) {
        println!("{}:", style("Configuration").bold());
        
        match DxConfig::load() {
            Ok(config) => {
                println!("  Project:  {}", config.project.name);
                println!("  Version:  {}", config.project.version);
                if let Some(desc) = &config.project.description {
                    println!("  Desc:     {}", desc);
                }
            }
            Err(_) => {
                println!("  {}", style("No configuration file found").dim());
                println!("  {}", style("Run 'dx config init' to create one").dim());
            }
        }
        
        // Show config file location
        if let Ok(path) = Self::find_config_path() {
            if let Some(p) = path {
                println!("  Path:     {}", p.display());
            }
        }
        println!();
    }

    /// Print diagnostic checks
    fn print_diagnostic_checks(&self) {
        println!("{}:", style("Checks").bold());
        
        // Check daemon socket/port accessibility
        let socket_check = self.check_daemon_socket();
        self.print_check_result("Daemon socket", &socket_check);
        
        // Check cache directory
        let cache_check = self.check_cache_directory();
        self.print_check_result("Cache directory", &cache_check);
        
        // Check config file
        let config_check = self.check_config_file();
        self.print_check_result("Config file", &config_check);
        
        println!();
    }

    /// Print a single check result
    fn print_check_result(&self, name: &str, result: &CheckResult) {
        match result {
            CheckResult::Pass => {
                println!("  {} {}", style("✓").green(), name);
            }
            CheckResult::Warn(msg) => {
                println!("  {} {} - {}", style("⚠").yellow(), name, style(msg).dim());
            }
            CheckResult::Fail(msg) => {
                println!("  {} {} - {}", style("✗").red(), name, msg);
            }
        }
    }

    /// Check daemon socket accessibility
    fn check_daemon_socket(&self) -> CheckResult {
        #[cfg(unix)]
        {
            let socket_path = DaemonClient::socket_path();
            if socket_path.exists() {
                if DaemonClient::is_daemon_running() {
                    CheckResult::Pass
                } else {
                    CheckResult::Warn("Socket exists but daemon not responding".to_string())
                }
            } else {
                CheckResult::Warn("Socket not found (daemon may not be running)".to_string())
            }
        }
        
        #[cfg(windows)]
        {
            if DaemonClient::is_daemon_running() {
                CheckResult::Pass
            } else {
                CheckResult::Warn("Daemon not running".to_string())
            }
        }
    }

    /// Check cache directory writability
    fn check_cache_directory(&self) -> CheckResult {
        let cache_dir = dirs::cache_dir().unwrap_or_else(std::env::temp_dir);
        let dx_cache = cache_dir.join("dx");
        
        if dx_cache.exists() {
            // Try to write a test file
            let test_file = dx_cache.join(".doctor-test");
            match std::fs::write(&test_file, "test") {
                Ok(_) => {
                    let _ = std::fs::remove_file(&test_file);
                    CheckResult::Pass
                }
                Err(e) => CheckResult::Fail(format!("Not writable: {}", e)),
            }
        } else {
            // Try to create it
            match std::fs::create_dir_all(&dx_cache) {
                Ok(_) => CheckResult::Pass,
                Err(e) => CheckResult::Fail(format!("Cannot create: {}", e)),
            }
        }
    }

    /// Check config file
    fn check_config_file(&self) -> CheckResult {
        match DxConfig::load() {
            Ok(_) => CheckResult::Pass,
            Err(_) => CheckResult::Warn("No config file found".to_string()),
        }
    }

    /// Find config file path
    fn find_config_path() -> Result<Option<PathBuf>> {
        let mut current = std::env::current_dir()?;
        
        loop {
            let toml_path = current.join("dx.toml");
            if toml_path.exists() {
                return Ok(Some(toml_path));
            }
            
            let dx_path = current.join("dx");
            if dx_path.exists() && dx_path.is_file() {
                return Ok(Some(dx_path));
            }
            
            match current.parent() {
                Some(parent) => current = parent.to_path_buf(),
                None => return Ok(None),
            }
        }
    }

    /// Execute with JSON output
    async fn execute_json(&self) -> Result<()> {
        use serde::Serialize;
        
        #[derive(Serialize)]
        struct DiagnosticOutput {
            cli_version: String,
            os: String,
            arch: String,
            daemon_running: bool,
            daemon_uptime: Option<u64>,
            config_found: bool,
            project_name: Option<String>,
            project_version: Option<String>,
            config_path: Option<String>,
            checks: Vec<CheckOutput>,
        }
        
        #[derive(Serialize)]
        struct CheckOutput {
            name: String,
            passed: bool,
            message: Option<String>,
        }
        
        let daemon_running = DaemonClient::is_daemon_running();
        let daemon_uptime = if daemon_running {
            DaemonClient::connect()
                .ok()
                .and_then(|mut c| c.get_status().ok())
                .map(|s| s.uptime_seconds)
        } else {
            None
        };
        
        let (config_found, project_name, project_version) = match DxConfig::load() {
            Ok(config) => (true, Some(config.project.name), Some(config.project.version)),
            Err(_) => (false, None, None),
        };
        
        let config_path = Self::find_config_path()
            .ok()
            .flatten()
            .map(|p| p.display().to_string());
        
        let checks = vec![
            CheckOutput {
                name: "daemon_socket".to_string(),
                passed: matches!(self.check_daemon_socket(), CheckResult::Pass),
                message: match self.check_daemon_socket() {
                    CheckResult::Pass => None,
                    CheckResult::Warn(m) | CheckResult::Fail(m) => Some(m),
                },
            },
            CheckOutput {
                name: "cache_directory".to_string(),
                passed: matches!(self.check_cache_directory(), CheckResult::Pass),
                message: match self.check_cache_directory() {
                    CheckResult::Pass => None,
                    CheckResult::Warn(m) | CheckResult::Fail(m) => Some(m),
                },
            },
            CheckOutput {
                name: "config_file".to_string(),
                passed: matches!(self.check_config_file(), CheckResult::Pass),
                message: match self.check_config_file() {
                    CheckResult::Pass => None,
                    CheckResult::Warn(m) | CheckResult::Fail(m) => Some(m),
                },
            },
        ];
        
        let output = DiagnosticOutput {
            cli_version: env!("CARGO_PKG_VERSION").to_string(),
            os: std::env::consts::OS.to_string(),
            arch: std::env::consts::ARCH.to_string(),
            daemon_running,
            daemon_uptime,
            config_found,
            project_name,
            project_version,
            config_path,
            checks,
        };
        
        println!("{}", serde_json::to_string_pretty(&output)?);
        Ok(())
    }
}

/// Result of a diagnostic check
enum CheckResult {
    Pass,
    Warn(String),
    Fail(String),
}
