//! DX Configuration System
//!
//! Loads configuration from the `dx` file (no extension) or `dx.toml`.
//! Supports unified configuration for driven, generator, and dcp.

use crate::constants::{
    DEFAULT_DCP_PORT, DEFAULT_DRIVEN_DEBOUNCE_MS, DEFAULT_FORGE_DEBOUNCE_MS, DEFAULT_LSP_PORT,
    DEFAULT_MAX_CONCURRENT_TOOLS, DEFAULT_MAX_CONNECTIONS, DEFAULT_MCP_PORT,
};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// Main DX configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DxConfig {
    pub project: ProjectConfig,
    pub forge: ForgeConfig,
    pub tools: ToolsConfig,
    #[serde(default)]
    pub driven: DrivenConfig,
    #[serde(default)]
    pub generator: GeneratorConfig,
    #[serde(default)]
    pub dcp: DcpConfig,
}

/// Project configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectConfig {
    pub name: String,
    pub version: String,
    pub title: Option<String>,
    pub description: Option<String>,
    pub author: Option<String>,
}

/// Forge daemon configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForgeConfig {
    pub socket_path: Option<PathBuf>,
    pub lsp_port: u16,
    pub auto_start: bool,
    pub watch_patterns: Vec<String>,
    pub ignore_patterns: Vec<String>,
    pub debounce_ms: u64,
    pub max_concurrent_tools: usize,
}

/// Tools configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolsConfig {
    pub enabled: Vec<String>,
    pub disabled: Vec<String>,
    pub custom: HashMap<String, CustomToolConfig>,
}

/// Custom tool configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomToolConfig {
    pub path: PathBuf,
    pub args: Vec<String>,
}

// ============================================================================
// Driven Configuration
// ============================================================================

/// Driven configuration section
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DrivenConfig {
    /// Enabled editors for sync
    #[serde(default)]
    pub editors: DrivenEditorConfig,
    /// Sync settings
    #[serde(default)]
    pub sync: DrivenSyncConfig,
    /// Template configuration
    #[serde(default)]
    pub templates: DrivenTemplateConfig,
    /// Spec-driven development settings
    #[serde(default)]
    pub spec: DrivenSpecConfig,
    /// Hooks configuration
    #[serde(default)]
    pub hooks: DrivenHooksConfig,
    /// Steering configuration
    #[serde(default)]
    pub steering: DrivenSteeringConfig,
}

/// Editor enablement configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DrivenEditorConfig {
    #[serde(default = "default_true")]
    pub cursor: bool,
    #[serde(default = "default_true")]
    pub copilot: bool,
    #[serde(default)]
    pub windsurf: bool,
    #[serde(default = "default_true")]
    pub claude: bool,
    #[serde(default)]
    pub aider: bool,
    #[serde(default)]
    pub cline: bool,
}

/// Sync configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DrivenSyncConfig {
    /// Watch for file changes
    #[serde(default = "default_true")]
    pub watch: bool,
    /// Automatically convert on change
    #[serde(default = "default_true")]
    pub auto_convert: bool,
    /// Source of truth file
    #[serde(default = "default_source_of_truth")]
    pub source_of_truth: String,
    /// Debounce time in milliseconds
    #[serde(default = "default_debounce")]
    pub debounce_ms: u64,
}

/// Template configuration
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DrivenTemplateConfig {
    /// Active persona templates
    #[serde(default)]
    pub personas: Vec<String>,
    /// Project type template
    pub project: Option<String>,
    /// Active standard templates
    #[serde(default)]
    pub standards: Vec<String>,
    /// Active workflow template
    pub workflow: Option<String>,
}

/// Spec-driven development configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DrivenSpecConfig {
    /// Specs directory
    #[serde(default = "default_specs_dir")]
    pub directory: String,
    /// Auto-create git branch for new specs
    #[serde(default)]
    pub auto_branch: bool,
    /// Constitution file path
    pub constitution: Option<String>,
}

/// Hooks configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DrivenHooksConfig {
    /// Hooks directory
    #[serde(default = "default_hooks_dir")]
    pub directory: String,
    /// Enable hooks system
    #[serde(default = "default_true")]
    pub enabled: bool,
}

/// Steering configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DrivenSteeringConfig {
    /// Steering files directory
    #[serde(default = "default_steering_dir")]
    pub directory: String,
}

// ============================================================================
// Generator Configuration
// ============================================================================

/// Generator configuration section
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratorConfig {
    /// Templates directory
    #[serde(default = "default_templates_dir")]
    pub templates_dir: String,
    /// Enable trigger system
    #[serde(default = "default_true")]
    pub triggers_enabled: bool,
    /// Trigger patterns
    #[serde(default)]
    pub triggers: Vec<TriggerPattern>,
    /// File-based triggers
    #[serde(default)]
    pub file_triggers: Vec<FileTrigger>,
    /// Protected region marker
    #[serde(default = "default_preserve_marker")]
    pub preserve_marker: String,
    /// Stats file path
    #[serde(default = "default_stats_path")]
    pub stats_path: String,
}

/// Trigger pattern configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TriggerPattern {
    /// Regex pattern to match
    pub pattern: String,
    /// Template to invoke
    pub template: String,
    /// Extract parameters from pattern
    #[serde(default)]
    pub extract_params: bool,
    /// Output directory
    pub output_dir: Option<String>,
}

/// File-based trigger configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileTrigger {
    /// File pattern to watch
    pub pattern: String,
    /// Template to invoke
    pub template: String,
    /// Output path pattern
    pub output: String,
}

// ============================================================================
// DCP Configuration
// ============================================================================

/// DCP configuration section
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DcpConfig {
    /// Server configuration
    #[serde(default)]
    pub server: DcpServerConfig,
    /// Security configuration
    #[serde(default)]
    pub security: DcpSecurityConfig,
    /// MCP compatibility settings
    #[serde(default)]
    pub compat: DcpCompatConfig,
}

/// DCP server configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DcpServerConfig {
    /// Host to bind to
    #[serde(default = "default_host")]
    pub host: String,
    /// Port to listen on
    #[serde(default = "default_dcp_port")]
    pub port: u16,
    /// Enable TLS
    #[serde(default)]
    pub tls: bool,
    /// TLS certificate path
    pub cert_path: Option<PathBuf>,
    /// TLS key path
    pub key_path: Option<PathBuf>,
    /// Maximum connections
    #[serde(default = "default_max_connections")]
    pub max_connections: usize,
}

/// DCP security configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DcpSecurityConfig {
    /// Enable Ed25519 signing
    #[serde(default = "default_true")]
    pub signing_enabled: bool,
    /// Private key path
    #[serde(default = "default_private_key_path")]
    pub private_key_path: String,
    /// Public key path
    #[serde(default = "default_public_key_path")]
    pub public_key_path: String,
    /// Enable replay protection
    #[serde(default = "default_true")]
    pub replay_protection: bool,
    /// Nonce expiration in seconds
    #[serde(default = "default_nonce_expiration")]
    pub nonce_expiration_secs: u64,
}

/// DCP MCP compatibility configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DcpCompatConfig {
    /// Enable hybrid mode (DCP + MCP)
    #[serde(default)]
    pub hybrid_mode: bool,
    /// MCP JSON-RPC port (when in hybrid mode)
    #[serde(default = "default_mcp_port")]
    pub mcp_port: u16,
    /// Auto-convert MCP requests to DCP
    #[serde(default = "default_true")]
    pub auto_convert: bool,
}

// ============================================================================
// Default Value Functions
// ============================================================================

fn default_true() -> bool {
    true
}
fn default_debounce() -> u64 {
    DEFAULT_DRIVEN_DEBOUNCE_MS
}
fn default_source_of_truth() -> String {
    ".driven/rules.drv".to_string()
}
fn default_specs_dir() -> String {
    ".driven/specs".to_string()
}
fn default_hooks_dir() -> String {
    ".driven/hooks".to_string()
}
fn default_steering_dir() -> String {
    ".driven/steering".to_string()
}
fn default_templates_dir() -> String {
    ".dx/templates".to_string()
}
fn default_preserve_marker() -> String {
    "// @dx:preserve".to_string()
}
fn default_stats_path() -> String {
    ".dx/stats.json".to_string()
}
fn default_host() -> String {
    "127.0.0.1".to_string()
}
fn default_dcp_port() -> u16 {
    DEFAULT_DCP_PORT
}
fn default_mcp_port() -> u16 {
    DEFAULT_MCP_PORT
}
fn default_max_connections() -> usize {
    DEFAULT_MAX_CONNECTIONS
}
fn default_private_key_path() -> String {
    ".dcp/keys/private.key".to_string()
}
fn default_public_key_path() -> String {
    ".dcp/keys/public.key".to_string()
}
fn default_nonce_expiration() -> u64 {
    300
}

// ============================================================================
// Default Implementations
// ============================================================================

impl Default for DrivenConfig {
    fn default() -> Self {
        Self {
            editors: DrivenEditorConfig::default(),
            sync: DrivenSyncConfig::default(),
            templates: DrivenTemplateConfig::default(),
            spec: DrivenSpecConfig::default(),
            hooks: DrivenHooksConfig::default(),
            steering: DrivenSteeringConfig::default(),
        }
    }
}

impl Default for DrivenEditorConfig {
    fn default() -> Self {
        Self {
            cursor: true,
            copilot: true,
            windsurf: false,
            claude: true,
            aider: false,
            cline: false,
        }
    }
}

impl Default for DrivenSyncConfig {
    fn default() -> Self {
        Self {
            watch: true,
            auto_convert: true,
            source_of_truth: default_source_of_truth(),
            debounce_ms: default_debounce(),
        }
    }
}

impl Default for DrivenSpecConfig {
    fn default() -> Self {
        Self {
            directory: default_specs_dir(),
            auto_branch: false,
            constitution: None,
        }
    }
}

impl Default for DrivenHooksConfig {
    fn default() -> Self {
        Self {
            directory: default_hooks_dir(),
            enabled: true,
        }
    }
}

impl Default for DrivenSteeringConfig {
    fn default() -> Self {
        Self {
            directory: default_steering_dir(),
        }
    }
}

impl Default for GeneratorConfig {
    fn default() -> Self {
        Self {
            templates_dir: default_templates_dir(),
            triggers_enabled: true,
            triggers: Vec::new(),
            file_triggers: Vec::new(),
            preserve_marker: default_preserve_marker(),
            stats_path: default_stats_path(),
        }
    }
}

impl Default for DcpConfig {
    fn default() -> Self {
        Self {
            server: DcpServerConfig::default(),
            security: DcpSecurityConfig::default(),
            compat: DcpCompatConfig::default(),
        }
    }
}

impl Default for DcpServerConfig {
    fn default() -> Self {
        Self {
            host: default_host(),
            port: default_dcp_port(),
            tls: false,
            cert_path: None,
            key_path: None,
            max_connections: default_max_connections(),
        }
    }
}

impl Default for DcpSecurityConfig {
    fn default() -> Self {
        Self {
            signing_enabled: true,
            private_key_path: default_private_key_path(),
            public_key_path: default_public_key_path(),
            replay_protection: true,
            nonce_expiration_secs: default_nonce_expiration(),
        }
    }
}

impl Default for DcpCompatConfig {
    fn default() -> Self {
        Self {
            hybrid_mode: false,
            mcp_port: default_mcp_port(),
            auto_convert: true,
        }
    }
}

impl Default for DxConfig {
    fn default() -> Self {
        Self {
            project: ProjectConfig::default(),
            forge: ForgeConfig::default(),
            tools: ToolsConfig::default(),
            driven: DrivenConfig::default(),
            generator: GeneratorConfig::default(),
            dcp: DcpConfig::default(),
        }
    }
}

impl Default for ProjectConfig {
    fn default() -> Self {
        Self {
            name: "dx-project".to_string(),
            version: "0.1.0".to_string(),
            title: None,
            description: None,
            author: None,
        }
    }
}

impl Default for ForgeConfig {
    fn default() -> Self {
        Self {
            socket_path: None,
            lsp_port: DEFAULT_LSP_PORT,
            auto_start: false,
            watch_patterns: vec![
                "**/*.ts".to_string(),
                "**/*.tsx".to_string(),
                "**/*.js".to_string(),
                "**/*.jsx".to_string(),
                "**/*.css".to_string(),
                "**/*.rs".to_string(),
                "**/*.dx".to_string(),
                "**/dx".to_string(),
            ],
            ignore_patterns: vec![
                "**/node_modules/**".to_string(),
                "**/.dx/**".to_string(),
                "**/target/**".to_string(),
                "**/dist/**".to_string(),
                "**/.git/**".to_string(),
            ],
            debounce_ms: DEFAULT_FORGE_DEBOUNCE_MS,
            max_concurrent_tools: DEFAULT_MAX_CONCURRENT_TOOLS,
        }
    }
}

impl Default for ToolsConfig {
    fn default() -> Self {
        Self {
            enabled: vec![],
            disabled: vec![],
            custom: HashMap::new(),
        }
    }
}

impl DxConfig {
    /// Load configuration from dx file or dx.toml
    pub fn load() -> Result<Self> {
        let config_path = Self::find_config_file()?;

        match config_path {
            Some(path) => {
                if path.extension().map(|e| e == "toml").unwrap_or(false) {
                    Self::parse_toml_file(&path)
                } else {
                    Self::parse_dx_file(&path)
                }
            }
            None => Ok(Self::default()),
        }
    }

    /// Load configuration from a specific path
    // Public API: Used for loading config from explicit paths
    #[allow(dead_code)]
    pub fn load_from(path: &PathBuf) -> Result<Self> {
        if path.extension().map(|e| e == "toml").unwrap_or(false) {
            Self::parse_toml_file(path)
        } else {
            Self::parse_dx_file(path)
        }
    }

    /// Find dx config file by searching up directory tree
    fn find_config_file() -> Result<Option<PathBuf>> {
        let mut current = std::env::current_dir()?;

        loop {
            // Check for dx.toml first (preferred)
            let toml_path = current.join("dx.toml");
            if toml_path.exists() && toml_path.is_file() {
                return Ok(Some(toml_path));
            }

            // Fall back to dx file
            let config_path = current.join("dx");
            if config_path.exists() && config_path.is_file() {
                return Ok(Some(config_path));
            }

            match current.parent() {
                Some(parent) => current = parent.to_path_buf(),
                None => return Ok(None),
            }
        }
    }

    /// Parse TOML configuration file
    fn parse_toml_file(path: &PathBuf) -> Result<Self> {
        let content = std::fs::read_to_string(path)
            .with_context(|| format!("Failed to read config file: {}", path.display()))?;
        let mut config: Self = toml::from_str(&content)
            .with_context(|| format!("Failed to parse TOML config file: {}", path.display()))?;

        // Apply environment variable overrides
        config.apply_env_overrides();

        Ok(config)
    }

    /// Parse dx file format
    fn parse_dx_file(path: &PathBuf) -> Result<Self> {
        let content = std::fs::read_to_string(path)
            .with_context(|| format!("Failed to read config file: {}", path.display()))?;
        let mut config = Self::default();

        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with("//") {
                continue;
            }

            // Parse key|value format
            if let Some((key, value)) = line.split_once('|') {
                match key {
                    "nm" => config.project.name = value.to_string(),
                    "v" => config.project.version = value.to_string(),
                    "tt" => config.project.title = Some(value.to_string()),
                    "ds" => config.project.description = Some(value.to_string()),
                    "au" => config.project.author = Some(value.to_string()),
                    _ => {}
                }
            }
        }

        // Apply environment variable overrides
        config.apply_env_overrides();

        Ok(config)
    }

    /// Apply environment variable overrides
    fn apply_env_overrides(&mut self) {
        // Forge overrides
        if let Ok(port) = std::env::var("DX_FORGE_PORT") {
            if let Ok(p) = port.parse() {
                self.forge.lsp_port = p;
            }
        }

        if let Ok(auto) = std::env::var("DX_FORGE_AUTO_START") {
            self.forge.auto_start = auto == "1" || auto.to_lowercase() == "true";
        }

        if let Ok(debounce) = std::env::var("DX_FORGE_DEBOUNCE_MS") {
            if let Ok(d) = debounce.parse() {
                self.forge.debounce_ms = d;
            }
        }

        // Driven overrides
        if let Ok(source) = std::env::var("DX_DRIVEN_SOURCE") {
            self.driven.sync.source_of_truth = source;
        }

        if let Ok(watch) = std::env::var("DX_DRIVEN_WATCH") {
            self.driven.sync.watch = watch == "1" || watch.to_lowercase() == "true";
        }

        // Generator overrides
        if let Ok(dir) = std::env::var("DX_GENERATOR_TEMPLATES_DIR") {
            self.generator.templates_dir = dir;
        }

        // DCP overrides
        if let Ok(port) = std::env::var("DX_DCP_PORT") {
            if let Ok(p) = port.parse() {
                self.dcp.server.port = p;
            }
        }

        if let Ok(host) = std::env::var("DX_DCP_HOST") {
            self.dcp.server.host = host;
        }

        if let Ok(hybrid) = std::env::var("DX_DCP_HYBRID") {
            self.dcp.compat.hybrid_mode = hybrid == "1" || hybrid.to_lowercase() == "true";
        }
    }

    /// Validate the configuration
    // Public API: Used for config validation before use
    #[allow(dead_code)]
    pub fn validate(&self) -> Result<Vec<String>> {
        let mut warnings = Vec::new();

        // Validate driven config
        if self.driven.sync.debounce_ms < 100 {
            warnings.push(
                "Driven sync debounce is very low (<100ms), may cause performance issues"
                    .to_string(),
            );
        }

        // Validate DCP config
        if self.dcp.server.port == 0 {
            warnings.push("DCP server port is 0, will use random port".to_string());
        }

        if self.dcp.security.nonce_expiration_secs < 60 {
            warnings.push(
                "DCP nonce expiration is very short (<60s), may cause replay issues".to_string(),
            );
        }

        // Validate generator config
        if self.generator.triggers_enabled
            && self.generator.triggers.is_empty()
            && self.generator.file_triggers.is_empty()
        {
            warnings.push("Generator triggers enabled but no triggers configured".to_string());
        }

        Ok(warnings)
    }
}
