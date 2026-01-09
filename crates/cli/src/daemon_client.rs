//! Daemon Client for CLI-Daemon Communication
//!
//! Provides IPC communication with the Forge daemon.
//! Includes retry logic with exponential backoff for resilient connections.

use crate::constants::{
    DAEMON_PROTOCOL_VERSION, DEFAULT_DAEMON_READ_TIMEOUT_SECS, DEFAULT_DAEMON_WRITE_TIMEOUT_SECS,
    DEFAULT_IPC_PORT,
};
use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::time::Duration;

#[cfg(unix)]
use std::os::unix::net::UnixStream;

#[cfg(windows)]
use std::net::TcpStream;

// ============================================================================
// RETRY CONFIGURATION
// ============================================================================

/// Configuration for connection retry behavior
#[derive(Debug, Clone)]
pub struct RetryConfig {
    /// Maximum number of connection attempts
    pub max_attempts: u32,
    /// Initial delay between retries in milliseconds
    pub initial_delay_ms: u64,
    /// Maximum delay between retries in milliseconds
    pub max_delay_ms: u64,
}

impl Default for RetryConfig {
    fn default() -> Self {
        Self {
            max_attempts: 3,
            initial_delay_ms: 100,
            max_delay_ms: 2000,
        }
    }
}

impl RetryConfig {
    /// Create a new RetryConfig with custom values
    pub fn new(max_attempts: u32, initial_delay_ms: u64, max_delay_ms: u64) -> Self {
        Self {
            max_attempts,
            initial_delay_ms,
            max_delay_ms,
        }
    }

    /// Calculate the delay for a given attempt (0-indexed)
    pub fn delay_for_attempt(&self, attempt: u32) -> Duration {
        let delay_ms = self.initial_delay_ms.saturating_mul(2u64.saturating_pow(attempt));
        Duration::from_millis(delay_ms.min(self.max_delay_ms))
    }
}

// ============================================================================
// IPC PROTOCOL TYPES
// ============================================================================

/// Handshake data for version compatibility checking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DaemonHandshake {
    /// Protocol version for IPC communication
    pub protocol_version: String,
    /// Client (CLI) version
    pub client_version: String,
}

impl DaemonHandshake {
    /// Create a new handshake with current versions
    pub fn new() -> Self {
        Self {
            protocol_version: DAEMON_PROTOCOL_VERSION.to_string(),
            client_version: env!("CARGO_PKG_VERSION").to_string(),
        }
    }
}

impl Default for DaemonHandshake {
    fn default() -> Self {
        Self::new()
    }
}

/// Commands sent to the daemon
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DaemonCommand {
    /// Handshake for version compatibility check
    Handshake(DaemonHandshake),
    GetStatus,
    ListTools,
    RunTool {
        name: String,
        args: Vec<String>,
    },
    EnableTool {
        name: String,
    },
    DisableTool {
        name: String,
    },
    GetBranchStatus,
    ApproveChange {
        id: String,
    },
    ApproveAllPending,
    RejectChange {
        id: String,
    },
    RejectAllPending,
    GetBranchHistory {
        limit: usize,
    },
    Shutdown {
        force: bool,
    },
    Ping,
}

/// Handshake response from daemon
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HandshakeResponse {
    /// Whether the handshake was successful
    pub compatible: bool,
    /// Daemon's protocol version
    pub daemon_protocol_version: String,
    /// Daemon version
    pub daemon_version: String,
    /// Warning message if versions are mismatched but compatible
    pub warning: Option<String>,
}

/// Responses from the daemon
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DaemonResponse {
    /// Handshake response with version info
    Handshake(HandshakeResponse),
    Status(DaemonStatus),
    ToolList(Vec<ToolInfo>),
    ToolResult(ToolResult),
    BranchStatus(BranchStatus),
    BranchHistory(Vec<BranchHistoryEntry>),
    Count(usize),
    Success,
    Error(String),
    Pong,
}

/// Daemon status information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DaemonStatus {
    pub state: String,
    pub uptime_seconds: u64,
    pub files_changed: u64,
    pub tools_executed: u64,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub errors: u64,
    pub lsp_events: u64,
    pub fs_events: u64,
}

/// Tool information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolInfo {
    pub id: String,
    pub name: String,
    pub version: String,
    pub status: String,
    pub is_dummy: bool,
    pub last_run: Option<String>,
    pub run_count: u64,
    pub error_count: u64,
}

/// Tool execution result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolResult {
    pub success: bool,
    pub warm_start: bool,
    pub cache_hits: u64,
    pub cache_misses: u64,
    pub output: Option<String>,
    pub error: Option<String>,
}

/// Branch status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BranchStatus {
    pub current_color: String,
    pub pending_changes: Vec<PendingChange>,
    pub auto_approved: u64,
    pub manual_approved: u64,
    pub rejected: u64,
}

/// Pending change
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingChange {
    pub id: String,
    pub path: String,
    pub change_type: String,
    pub color: String,
    pub timestamp: String,
    pub tool: Option<String>,
}

/// Branch history entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BranchHistoryEntry {
    pub timestamp: String,
    pub path: String,
    pub color: String,
    pub action: String,
}

// ============================================================================
// DAEMON CLIENT
// ============================================================================

/// Client for communicating with the Forge daemon
pub struct DaemonClient {
    #[cfg(unix)]
    stream: UnixStream,
    #[cfg(windows)]
    stream: TcpStream,
    /// Whether handshake has been performed
    handshake_done: bool,
}

impl DaemonClient {
    /// Check if the daemon is running
    pub fn is_daemon_running() -> bool {
        // Check PID file first
        if let Some(pid) = Self::read_pid_file() {
            // Verify process is actually running
            #[cfg(unix)]
            {
                use std::process::Command;
                let output = Command::new("kill").arg("-0").arg(pid.to_string()).output();
                if let Ok(o) = output {
                    if o.status.success() {
                        return true;
                    }
                }
            }
            #[cfg(windows)]
            {
                use std::process::Command;
                let output =
                    Command::new("tasklist").arg("/FI").arg(format!("PID eq {}", pid)).output();
                if let Ok(o) = output {
                    let stdout = String::from_utf8_lossy(&o.stdout);
                    if stdout.contains(&pid.to_string()) {
                        return true;
                    }
                }
            }
        }

        // Try to connect as fallback
        Self::connect().is_ok()
    }

    /// Connect to the daemon
    pub fn connect() -> Result<Self> {
        #[cfg(unix)]
        {
            let socket_path = Self::socket_path();
            let stream = UnixStream::connect(&socket_path).map_err(|e| {
                anyhow!("Failed to connect to daemon at {}: {}", socket_path.display(), e)
            })?;
            stream.set_read_timeout(Some(std::time::Duration::from_secs(
                DEFAULT_DAEMON_READ_TIMEOUT_SECS,
            )))?;
            stream.set_write_timeout(Some(std::time::Duration::from_secs(
                DEFAULT_DAEMON_WRITE_TIMEOUT_SECS,
            )))?;
            Ok(Self {
                stream,
                handshake_done: false,
            })
        }

        #[cfg(windows)]
        {
            let port = Self::ipc_port();
            let stream = TcpStream::connect(format!("127.0.0.1:{}", port))
                .map_err(|e| anyhow!("Failed to connect to daemon on port {}: {}", port, e))?;
            stream.set_read_timeout(Some(std::time::Duration::from_secs(
                DEFAULT_DAEMON_READ_TIMEOUT_SECS,
            )))?;
            stream.set_write_timeout(Some(std::time::Duration::from_secs(
                DEFAULT_DAEMON_WRITE_TIMEOUT_SECS,
            )))?;
            Ok(Self {
                stream,
                handshake_done: false,
            })
        }
    }

    /// Connect to the daemon and perform version handshake
    pub fn connect_with_handshake() -> Result<Self> {
        let mut client = Self::connect()?;
        client.perform_handshake()?;
        Ok(client)
    }

    /// Connect to the daemon with retry logic and exponential backoff
    ///
    /// This method will attempt to connect multiple times with increasing delays
    /// between attempts. Use this for more resilient connections.
    pub fn connect_with_retry(config: RetryConfig) -> Result<Self> {
        let mut last_error = None;
        let mut delay = Duration::from_millis(config.initial_delay_ms);
        let max_delay = Duration::from_millis(config.max_delay_ms);

        for attempt in 1..=config.max_attempts {
            tracing::debug!(
                "Connection attempt {}/{} to daemon",
                attempt,
                config.max_attempts
            );

            match Self::connect() {
                Ok(client) => {
                    if attempt > 1 {
                        tracing::debug!("Successfully connected on attempt {}", attempt);
                    }
                    return Ok(client);
                }
                Err(e) => {
                    last_error = Some(e);
                    if attempt < config.max_attempts {
                        tracing::debug!(
                            "Connection attempt {} failed, retrying in {:?}",
                            attempt,
                            delay
                        );
                        std::thread::sleep(delay);
                        // Exponential backoff: double the delay, capped at max
                        delay = (delay * 2).min(max_delay);
                    }
                }
            }
        }

        // All attempts failed
        let err = last_error.unwrap();
        Err(err).context(
            "Failed to connect to daemon after multiple attempts. \
             Is the daemon running? Try 'dx forge start'"
        )
    }

    /// Connect to the daemon with retry logic and perform version handshake
    pub fn connect_with_retry_and_handshake(config: RetryConfig) -> Result<Self> {
        let mut client = Self::connect_with_retry(config)?;
        let response = client.perform_handshake()?;
        
        // Fail hard on incompatibility
        if !response.compatible {
            return Err(anyhow!(
                "Protocol version mismatch: CLI={}, Daemon={}. \
                 Please run 'dx forge stop' and restart the daemon.",
                DAEMON_PROTOCOL_VERSION,
                response.daemon_protocol_version
            ));
        }
        
        Ok(client)
    }

    /// Perform version compatibility handshake
    ///
    /// This method checks protocol version compatibility with the daemon.
    /// If versions are incompatible, it returns an error and refuses to proceed.
    pub fn perform_handshake(&mut self) -> Result<HandshakeResponse> {
        if self.handshake_done {
            return Err(anyhow!("Handshake already performed"));
        }

        let handshake = DaemonHandshake::new();
        match self.send(DaemonCommand::Handshake(handshake))? {
            DaemonResponse::Handshake(response) => {
                self.handshake_done = true;

                // Display warning if versions are mismatched but compatible
                if let Some(warning) = &response.warning {
                    tracing::warn!("{}", warning);
                }

                // Fail hard on incompatibility - do not proceed with daemon operations
                if !response.compatible {
                    return Err(anyhow!(
                        "Protocol version mismatch: CLI={}, Daemon={}. \
                         Please run 'dx forge stop' and restart the daemon.",
                        DAEMON_PROTOCOL_VERSION,
                        response.daemon_protocol_version
                    ));
                }

                Ok(response)
            }
            DaemonResponse::Error(e) => Err(anyhow!("Handshake failed: {}", e)),
            _ => {
                // Daemon might be older version without handshake support
                self.handshake_done = true;
                tracing::warn!(
                    "Daemon does not support handshake protocol. Consider upgrading the daemon."
                );
                Ok(HandshakeResponse {
                    compatible: true,
                    daemon_protocol_version: "unknown".to_string(),
                    daemon_version: "unknown".to_string(),
                    warning: Some("Daemon does not support version handshake".to_string()),
                })
            }
        }
    }

    /// Send a command and receive response
    fn send(&mut self, cmd: DaemonCommand) -> Result<DaemonResponse> {
        let json = serde_json::to_string(&cmd)?;
        writeln!(self.stream, "{}", json)?;
        self.stream.flush()?;

        let mut reader = BufReader::new(&self.stream);
        let mut response = String::new();
        reader.read_line(&mut response)?;

        let resp: DaemonResponse = serde_json::from_str(&response)?;
        Ok(resp)
    }

    /// Get daemon status
    pub fn get_status(&mut self) -> Result<DaemonStatus> {
        match self.send(DaemonCommand::GetStatus)? {
            DaemonResponse::Status(status) => Ok(status),
            DaemonResponse::Error(e) => Err(anyhow!("{}", e)),
            _ => Err(anyhow!("Unexpected response")),
        }
    }

    /// List all tools
    pub fn list_tools(&mut self) -> Result<Vec<ToolInfo>> {
        match self.send(DaemonCommand::ListTools)? {
            DaemonResponse::ToolList(tools) => Ok(tools),
            DaemonResponse::Error(e) => Err(anyhow!("{}", e)),
            _ => Err(anyhow!("Unexpected response")),
        }
    }

    /// Run a specific tool
    pub fn run_tool(&mut self, name: &str, args: Vec<String>) -> Result<ToolResult> {
        match self.send(DaemonCommand::RunTool {
            name: name.to_string(),
            args,
        })? {
            DaemonResponse::ToolResult(result) => Ok(result),
            DaemonResponse::Error(e) => Err(anyhow!("{}", e)),
            _ => Err(anyhow!("Unexpected response")),
        }
    }

    /// Enable a tool
    pub fn enable_tool(&mut self, name: &str) -> Result<()> {
        match self.send(DaemonCommand::EnableTool {
            name: name.to_string(),
        })? {
            DaemonResponse::Success => Ok(()),
            DaemonResponse::Error(e) => Err(anyhow!("{}", e)),
            _ => Err(anyhow!("Unexpected response")),
        }
    }

    /// Disable a tool
    pub fn disable_tool(&mut self, name: &str) -> Result<()> {
        match self.send(DaemonCommand::DisableTool {
            name: name.to_string(),
        })? {
            DaemonResponse::Success => Ok(()),
            DaemonResponse::Error(e) => Err(anyhow!("{}", e)),
            _ => Err(anyhow!("Unexpected response")),
        }
    }

    /// Get branch status
    pub fn get_branch_status(&mut self) -> Result<BranchStatus> {
        match self.send(DaemonCommand::GetBranchStatus)? {
            DaemonResponse::BranchStatus(status) => Ok(status),
            DaemonResponse::Error(e) => Err(anyhow!("{}", e)),
            _ => Err(anyhow!("Unexpected response")),
        }
    }

    /// Approve a specific change
    pub fn approve_change(&mut self, id: &str) -> Result<()> {
        match self.send(DaemonCommand::ApproveChange { id: id.to_string() })? {
            DaemonResponse::Success => Ok(()),
            DaemonResponse::Error(e) => Err(anyhow!("{}", e)),
            _ => Err(anyhow!("Unexpected response")),
        }
    }

    /// Approve all pending changes
    pub fn approve_all_pending(&mut self) -> Result<usize> {
        match self.send(DaemonCommand::ApproveAllPending)? {
            DaemonResponse::Count(n) => Ok(n),
            DaemonResponse::Error(e) => Err(anyhow!("{}", e)),
            _ => Err(anyhow!("Unexpected response")),
        }
    }

    /// Reject a specific change
    pub fn reject_change(&mut self, id: &str) -> Result<()> {
        match self.send(DaemonCommand::RejectChange { id: id.to_string() })? {
            DaemonResponse::Success => Ok(()),
            DaemonResponse::Error(e) => Err(anyhow!("{}", e)),
            _ => Err(anyhow!("Unexpected response")),
        }
    }

    /// Reject all pending changes
    pub fn reject_all_pending(&mut self) -> Result<usize> {
        match self.send(DaemonCommand::RejectAllPending)? {
            DaemonResponse::Count(n) => Ok(n),
            DaemonResponse::Error(e) => Err(anyhow!("{}", e)),
            _ => Err(anyhow!("Unexpected response")),
        }
    }

    /// Get branch history
    pub fn get_branch_history(&mut self, limit: usize) -> Result<Vec<BranchHistoryEntry>> {
        match self.send(DaemonCommand::GetBranchHistory { limit })? {
            DaemonResponse::BranchHistory(history) => Ok(history),
            DaemonResponse::Error(e) => Err(anyhow!("{}", e)),
            _ => Err(anyhow!("Unexpected response")),
        }
    }

    /// Send shutdown command
    pub fn send_shutdown(&mut self, force: bool) -> Result<()> {
        match self.send(DaemonCommand::Shutdown { force })? {
            DaemonResponse::Success => Ok(()),
            DaemonResponse::Error(e) => Err(anyhow!("{}", e)),
            _ => Err(anyhow!("Unexpected response")),
        }
    }

    /// Get socket path (Unix)
    #[cfg(unix)]
    pub fn socket_path() -> PathBuf {
        let runtime_dir = std::env::var("XDG_RUNTIME_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| std::env::temp_dir());
        runtime_dir.join("dx-forge.sock")
    }

    /// Get IPC port (Windows)
    #[cfg(windows)]
    pub fn ipc_port() -> u16 {
        std::env::var("DX_FORGE_IPC_PORT")
            .ok()
            .and_then(|p| p.parse().ok())
            .unwrap_or(DEFAULT_IPC_PORT)
    }

    /// Get PID file path
    pub fn pid_path() -> PathBuf {
        let runtime_dir = std::env::var("XDG_RUNTIME_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| std::env::temp_dir());
        runtime_dir.join("dx-forge.pid")
    }

    /// Get log file path
    pub fn log_path() -> PathBuf {
        let cache_dir = dirs::cache_dir().unwrap_or_else(std::env::temp_dir);
        cache_dir.join("dx").join("forge.log")
    }

    /// Read PID from file
    pub fn read_pid_file() -> Option<u32> {
        let pid_path = Self::pid_path();
        std::fs::read_to_string(pid_path).ok().and_then(|s| s.trim().parse().ok())
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_retry_config_default() {
        let config = RetryConfig::default();
        assert_eq!(config.max_attempts, 3);
        assert_eq!(config.initial_delay_ms, 100);
        assert_eq!(config.max_delay_ms, 2000);
    }

    #[test]
    fn test_retry_config_custom() {
        let config = RetryConfig::new(5, 50, 1000);
        assert_eq!(config.max_attempts, 5);
        assert_eq!(config.initial_delay_ms, 50);
        assert_eq!(config.max_delay_ms, 1000);
    }

    #[test]
    fn test_delay_for_attempt_exponential() {
        let config = RetryConfig::new(5, 100, 2000);
        
        // Attempt 0: 100ms * 2^0 = 100ms
        assert_eq!(config.delay_for_attempt(0), Duration::from_millis(100));
        
        // Attempt 1: 100ms * 2^1 = 200ms
        assert_eq!(config.delay_for_attempt(1), Duration::from_millis(200));
        
        // Attempt 2: 100ms * 2^2 = 400ms
        assert_eq!(config.delay_for_attempt(2), Duration::from_millis(400));
        
        // Attempt 3: 100ms * 2^3 = 800ms
        assert_eq!(config.delay_for_attempt(3), Duration::from_millis(800));
        
        // Attempt 4: 100ms * 2^4 = 1600ms
        assert_eq!(config.delay_for_attempt(4), Duration::from_millis(1600));
        
        // Attempt 5: 100ms * 2^5 = 3200ms, but capped at 2000ms
        assert_eq!(config.delay_for_attempt(5), Duration::from_millis(2000));
    }

    #[test]
    fn test_delay_capped_at_max() {
        let config = RetryConfig::new(10, 100, 500);
        
        // All delays should be capped at 500ms
        for attempt in 0..10 {
            let delay = config.delay_for_attempt(attempt);
            assert!(delay <= Duration::from_millis(500));
        }
    }
}
