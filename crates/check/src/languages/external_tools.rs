//! External Tool Manager for Multi-Language Support
//!
//! This module provides functionality for discovering, installing, and managing
//! external tools like clang-format, rustfmt, ktlint, etc.

use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::languages::Diagnostic;

/// Error type for tool installation failures
#[derive(Debug, Clone)]
pub struct InstallError {
    /// The tool that failed to install
    pub tool: String,
    /// Error message
    pub message: String,
    /// Installation instructions for manual installation
    pub instructions: String,
}

impl InstallError {
    /// Create a new install error
    pub fn new(tool: impl Into<String>, message: impl Into<String>, instructions: impl Into<String>) -> Self {
        Self {
            tool: tool.into(),
            message: message.into(),
            instructions: instructions.into(),
        }
    }

    /// Convert to a diagnostic
    pub fn to_diagnostic(&self, file_path: &str) -> Diagnostic {
        Diagnostic::error(
            file_path,
            format!("{}: {}\n\n{}", self.tool, self.message, self.instructions),
            format!("tool/{}", self.tool),
        )
    }
}

impl std::fmt::Display for InstallError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Failed to install {}: {}", self.tool, self.message)
    }
}

impl std::error::Error for InstallError {}

/// Detected operating system
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperatingSystem {
    Windows,
    MacOS,
    Linux,
}

impl OperatingSystem {
    /// Detect the current operating system
    pub fn detect() -> Self {
        if cfg!(target_os = "windows") {
            OperatingSystem::Windows
        } else if cfg!(target_os = "macos") {
            OperatingSystem::MacOS
        } else {
            OperatingSystem::Linux
        }
    }
}


/// Package manager detection result
#[derive(Debug, Clone)]
pub struct PackageManager {
    /// Name of the package manager
    pub name: String,
    /// Path to the package manager executable
    pub path: PathBuf,
}

impl PackageManager {
    /// Create a new package manager
    pub fn new(name: impl Into<String>, path: PathBuf) -> Self {
        Self {
            name: name.into(),
            path,
        }
    }
}

/// External tool manager for discovering and installing tools
pub struct ExternalToolManager;

impl ExternalToolManager {
    /// Find a tool in PATH or common locations
    ///
    /// # Arguments
    /// * `name` - Name of the tool to find (e.g., "clang-format", "rustfmt")
    ///
    /// # Returns
    /// * `Some(PathBuf)` - Path to the tool if found
    /// * `None` - Tool not found
    pub fn find_tool(name: &str) -> Option<PathBuf> {
        // First, try to find in PATH using `which` (Unix) or `where` (Windows)
        if let Some(path) = Self::find_in_path(name) {
            return Some(path);
        }

        // Try common installation locations
        Self::find_in_common_locations(name)
    }

    /// Find a tool in the system PATH
    fn find_in_path(name: &str) -> Option<PathBuf> {
        let os = OperatingSystem::detect();
        
        let (cmd, args) = match os {
            OperatingSystem::Windows => ("where", vec![name]),
            _ => ("which", vec![name]),
        };

        let output = Command::new(cmd)
            .args(&args)
            .output()
            .ok()?;

        if output.status.success() {
            let path_str = String::from_utf8_lossy(&output.stdout);
            let path = path_str.lines().next()?.trim();
            if !path.is_empty() {
                return Some(PathBuf::from(path));
            }
        }

        None
    }

    /// Find a tool in common installation locations
    fn find_in_common_locations(name: &str) -> Option<PathBuf> {
        let os = OperatingSystem::detect();
        let locations = Self::get_common_locations(name, os);

        for location in locations {
            if location.exists() && location.is_file() {
                return Some(location);
            }
        }

        None
    }

    /// Get common installation locations for a tool
    fn get_common_locations(name: &str, os: OperatingSystem) -> Vec<PathBuf> {
        let mut locations = Vec::new();
        let exe_suffix = if os == OperatingSystem::Windows { ".exe" } else { "" };
        let tool_name = format!("{}{}", name, exe_suffix);

        match os {
            OperatingSystem::Windows => {
                // Common Windows locations
                if let Ok(program_files) = env::var("ProgramFiles") {
                    locations.push(PathBuf::from(&program_files).join("LLVM").join("bin").join(&tool_name));
                }
                if let Ok(program_files_x86) = env::var("ProgramFiles(x86)") {
                    locations.push(PathBuf::from(&program_files_x86).join("LLVM").join("bin").join(&tool_name));
                }
                if let Ok(local_app_data) = env::var("LOCALAPPDATA") {
                    locations.push(PathBuf::from(&local_app_data).join("Programs").join(&tool_name));
                }
                // Chocolatey
                locations.push(PathBuf::from("C:\\ProgramData\\chocolatey\\bin").join(&tool_name));
                // Scoop
                if let Ok(userprofile) = env::var("USERPROFILE") {
                    locations.push(PathBuf::from(&userprofile).join("scoop").join("shims").join(&tool_name));
                }
                // Cargo bin
                if let Ok(cargo_home) = env::var("CARGO_HOME") {
                    locations.push(PathBuf::from(&cargo_home).join("bin").join(&tool_name));
                } else if let Ok(userprofile) = env::var("USERPROFILE") {
                    locations.push(PathBuf::from(&userprofile).join(".cargo").join("bin").join(&tool_name));
                }
            }
            OperatingSystem::MacOS => {
                // Homebrew locations
                locations.push(PathBuf::from("/opt/homebrew/bin").join(&tool_name));
                locations.push(PathBuf::from("/usr/local/bin").join(&tool_name));
                // Cargo bin
                if let Ok(home) = env::var("HOME") {
                    locations.push(PathBuf::from(&home).join(".cargo").join("bin").join(&tool_name));
                }
            }
            OperatingSystem::Linux => {
                // Common Linux locations
                locations.push(PathBuf::from("/usr/bin").join(&tool_name));
                locations.push(PathBuf::from("/usr/local/bin").join(&tool_name));
                locations.push(PathBuf::from("/snap/bin").join(&tool_name));
                // Cargo bin
                if let Ok(home) = env::var("HOME") {
                    locations.push(PathBuf::from(&home).join(".cargo").join("bin").join(&tool_name));
                }
            }
        }

        locations
    }


    /// Attempt automatic installation of a tool
    ///
    /// # Arguments
    /// * `name` - Name of the tool to install
    ///
    /// # Returns
    /// * `Ok(PathBuf)` - Path to the installed tool
    /// * `Err(InstallError)` - Installation failed
    pub fn install_tool(name: &str) -> Result<PathBuf, InstallError> {
        let os = OperatingSystem::detect();

        // Try to install using available package managers
        let result = match os {
            OperatingSystem::Windows => Self::install_windows(name),
            OperatingSystem::MacOS => Self::install_macos(name),
            OperatingSystem::Linux => Self::install_linux(name),
        };

        match result {
            Ok(path) => Ok(path),
            Err(e) => Err(InstallError::new(
                name,
                e,
                Self::get_install_instructions(name),
            )),
        }
    }

    /// Install a tool on Windows
    fn install_windows(name: &str) -> Result<PathBuf, String> {
        // Try Chocolatey first
        if Self::has_package_manager("choco") {
            let package = Self::get_chocolatey_package(name);
            if let Some(pkg) = package {
                let output = Command::new("choco")
                    .args(["install", &pkg, "-y"])
                    .output()
                    .map_err(|e| format!("Failed to run choco: {}", e))?;

                if output.status.success() {
                    if let Some(path) = Self::find_tool(name) {
                        return Ok(path);
                    }
                }
            }
        }

        // Try Scoop
        if Self::has_package_manager("scoop") {
            let package = Self::get_scoop_package(name);
            if let Some(pkg) = package {
                let output = Command::new("scoop")
                    .args(["install", &pkg])
                    .output()
                    .map_err(|e| format!("Failed to run scoop: {}", e))?;

                if output.status.success() {
                    if let Some(path) = Self::find_tool(name) {
                        return Ok(path);
                    }
                }
            }
        }

        // Try rustup for Rust tools
        if name == "rustfmt" || name == "cargo-clippy" || name == "clippy-driver" {
            return Self::install_rust_tool(name);
        }

        Err(format!("No package manager available to install {}", name))
    }

    /// Install a tool on macOS
    fn install_macos(name: &str) -> Result<PathBuf, String> {
        // Try Homebrew
        if Self::has_package_manager("brew") {
            let package = Self::get_homebrew_package(name);
            if let Some(pkg) = package {
                let output = Command::new("brew")
                    .args(["install", &pkg])
                    .output()
                    .map_err(|e| format!("Failed to run brew: {}", e))?;

                if output.status.success() {
                    if let Some(path) = Self::find_tool(name) {
                        return Ok(path);
                    }
                }
            }
        }

        // Try rustup for Rust tools
        if name == "rustfmt" || name == "cargo-clippy" || name == "clippy-driver" {
            return Self::install_rust_tool(name);
        }

        Err(format!("No package manager available to install {}", name))
    }

    /// Install a tool on Linux
    fn install_linux(name: &str) -> Result<PathBuf, String> {
        // Try apt-get (Debian/Ubuntu)
        if Self::has_package_manager("apt-get") {
            let package = Self::get_apt_package(name);
            if let Some(pkg) = package {
                let output = Command::new("sudo")
                    .args(["apt-get", "install", "-y", &pkg])
                    .output()
                    .map_err(|e| format!("Failed to run apt-get: {}", e))?;

                if output.status.success() {
                    if let Some(path) = Self::find_tool(name) {
                        return Ok(path);
                    }
                }
            }
        }

        // Try dnf (Fedora/RHEL)
        if Self::has_package_manager("dnf") {
            let package = Self::get_dnf_package(name);
            if let Some(pkg) = package {
                let output = Command::new("sudo")
                    .args(["dnf", "install", "-y", &pkg])
                    .output()
                    .map_err(|e| format!("Failed to run dnf: {}", e))?;

                if output.status.success() {
                    if let Some(path) = Self::find_tool(name) {
                        return Ok(path);
                    }
                }
            }
        }

        // Try pacman (Arch)
        if Self::has_package_manager("pacman") {
            let package = Self::get_pacman_package(name);
            if let Some(pkg) = package {
                let output = Command::new("sudo")
                    .args(["pacman", "-S", "--noconfirm", &pkg])
                    .output()
                    .map_err(|e| format!("Failed to run pacman: {}", e))?;

                if output.status.success() {
                    if let Some(path) = Self::find_tool(name) {
                        return Ok(path);
                    }
                }
            }
        }

        // Try rustup for Rust tools
        if name == "rustfmt" || name == "cargo-clippy" || name == "clippy-driver" {
            return Self::install_rust_tool(name);
        }

        Err(format!("No package manager available to install {}", name))
    }


    /// Install Rust tools via rustup
    fn install_rust_tool(name: &str) -> Result<PathBuf, String> {
        let component = match name {
            "rustfmt" => "rustfmt",
            "cargo-clippy" | "clippy-driver" => "clippy",
            _ => return Err(format!("Unknown Rust tool: {}", name)),
        };

        let output = Command::new("rustup")
            .args(["component", "add", component])
            .output()
            .map_err(|e| format!("Failed to run rustup: {}", e))?;

        if output.status.success() {
            if let Some(path) = Self::find_tool(name) {
                return Ok(path);
            }
        }

        Err(format!("Failed to install {} via rustup", name))
    }

    /// Check if a package manager is available
    fn has_package_manager(name: &str) -> bool {
        Self::find_in_path(name).is_some()
    }

    /// Get Chocolatey package name for a tool
    fn get_chocolatey_package(tool: &str) -> Option<String> {
        match tool {
            "clang-format" | "clang-tidy" => Some("llvm".to_string()),
            "ktlint" => Some("ktlint".to_string()),
            "ruff" => Some("ruff".to_string()),
            "gofmt" | "go" => Some("golang".to_string()),
            _ => None,
        }
    }

    /// Get Scoop package name for a tool
    fn get_scoop_package(tool: &str) -> Option<String> {
        match tool {
            "clang-format" | "clang-tidy" => Some("llvm".to_string()),
            "ktlint" => Some("ktlint".to_string()),
            "ruff" => Some("ruff".to_string()),
            "gofmt" | "go" => Some("go".to_string()),
            _ => None,
        }
    }

    /// Get Homebrew package name for a tool
    fn get_homebrew_package(tool: &str) -> Option<String> {
        match tool {
            "clang-format" | "clang-tidy" => Some("llvm".to_string()),
            "ktlint" => Some("ktlint".to_string()),
            "ruff" => Some("ruff".to_string()),
            "gofmt" | "go" => Some("go".to_string()),
            _ => None,
        }
    }

    /// Get apt package name for a tool
    fn get_apt_package(tool: &str) -> Option<String> {
        match tool {
            "clang-format" => Some("clang-format".to_string()),
            "clang-tidy" => Some("clang-tidy".to_string()),
            "ktlint" => None, // Not available in apt
            "gofmt" | "go" => Some("golang".to_string()),
            _ => None,
        }
    }

    /// Get dnf package name for a tool
    fn get_dnf_package(tool: &str) -> Option<String> {
        match tool {
            "clang-format" | "clang-tidy" => Some("clang-tools-extra".to_string()),
            "ktlint" => None, // Not available in dnf
            "gofmt" | "go" => Some("golang".to_string()),
            _ => None,
        }
    }

    /// Get pacman package name for a tool
    fn get_pacman_package(tool: &str) -> Option<String> {
        match tool {
            "clang-format" | "clang-tidy" => Some("clang".to_string()),
            "ktlint" => None, // Not available in pacman
            "gofmt" | "go" => Some("go".to_string()),
            _ => None,
        }
    }

    /// Get platform-specific installation instructions for a tool
    ///
    /// # Arguments
    /// * `name` - Name of the tool
    ///
    /// # Returns
    /// A string containing installation instructions
    pub fn get_install_instructions(name: &str) -> String {
        let os = OperatingSystem::detect();

        match name {
            "clang-format" | "clang-tidy" => Self::get_clang_instructions(os),
            "rustfmt" | "cargo-clippy" | "clippy-driver" => Self::get_rust_instructions(name),
            "ktlint" => Self::get_ktlint_instructions(os),
            "ruff" => Self::get_ruff_instructions(os),
            "gofmt" | "go" => Self::get_go_instructions(os),
            _ => format!("Please install {} manually.", name),
        }
    }

    fn get_clang_instructions(os: OperatingSystem) -> String {
        match os {
            OperatingSystem::Windows => {
                "To install clang-format and clang-tidy on Windows:\n\n\
                 Option 1 - Chocolatey:\n\
                   choco install llvm\n\n\
                 Option 2 - Scoop:\n\
                   scoop install llvm\n\n\
                 Option 3 - Download from LLVM:\n\
                   https://releases.llvm.org/download.html"
                    .to_string()
            }
            OperatingSystem::MacOS => {
                "To install clang-format and clang-tidy on macOS:\n\n\
                 Option 1 - Homebrew:\n\
                   brew install llvm\n\n\
                 Option 2 - Xcode Command Line Tools:\n\
                   xcode-select --install"
                    .to_string()
            }
            OperatingSystem::Linux => {
                "To install clang-format and clang-tidy on Linux:\n\n\
                 Debian/Ubuntu:\n\
                   sudo apt-get install clang-format clang-tidy\n\n\
                 Fedora/RHEL:\n\
                   sudo dnf install clang-tools-extra\n\n\
                 Arch Linux:\n\
                   sudo pacman -S clang"
                    .to_string()
            }
        }
    }

    fn get_rust_instructions(tool: &str) -> String {
        let component = match tool {
            "rustfmt" => "rustfmt",
            "cargo-clippy" | "clippy-driver" => "clippy",
            _ => tool,
        };

        format!(
            "To install {}:\n\n\
             If you have rustup installed:\n\
               rustup component add {}\n\n\
             If you don't have Rust installed:\n\
               Visit https://rustup.rs/ to install Rust and rustup",
            tool, component
        )
    }

    fn get_ktlint_instructions(os: OperatingSystem) -> String {
        match os {
            OperatingSystem::Windows => {
                "To install ktlint on Windows:\n\n\
                 Option 1 - Chocolatey:\n\
                   choco install ktlint\n\n\
                 Option 2 - Scoop:\n\
                   scoop install ktlint\n\n\
                 Option 3 - Manual download:\n\
                   Download from https://github.com/pinterest/ktlint/releases"
                    .to_string()
            }
            OperatingSystem::MacOS => {
                "To install ktlint on macOS:\n\n\
                 Option 1 - Homebrew:\n\
                   brew install ktlint\n\n\
                 Option 2 - Manual download:\n\
                   Download from https://github.com/pinterest/ktlint/releases"
                    .to_string()
            }
            OperatingSystem::Linux => {
                "To install ktlint on Linux:\n\n\
                 Option 1 - Snap:\n\
                   sudo snap install ktlint\n\n\
                 Option 2 - Manual download:\n\
                   curl -sSLO https://github.com/pinterest/ktlint/releases/download/1.0.0/ktlint\n\
                   chmod +x ktlint\n\
                   sudo mv ktlint /usr/local/bin/"
                    .to_string()
            }
        }
    }

    fn get_ruff_instructions(os: OperatingSystem) -> String {
        match os {
            OperatingSystem::Windows => {
                "To install ruff on Windows:\n\n\
                 Option 1 - pip:\n\
                   pip install ruff\n\n\
                 Option 2 - pipx:\n\
                   pipx install ruff\n\n\
                 Option 3 - Scoop:\n\
                   scoop install ruff\n\n\
                 Option 4 - Chocolatey:\n\
                   choco install ruff"
                    .to_string()
            }
            OperatingSystem::MacOS => {
                "To install ruff on macOS:\n\n\
                 Option 1 - Homebrew:\n\
                   brew install ruff\n\n\
                 Option 2 - pip:\n\
                   pip install ruff\n\n\
                 Option 3 - pipx:\n\
                   pipx install ruff"
                    .to_string()
            }
            OperatingSystem::Linux => {
                "To install ruff on Linux:\n\n\
                 Option 1 - pip:\n\
                   pip install ruff\n\n\
                 Option 2 - pipx:\n\
                   pipx install ruff\n\n\
                 Option 3 - Cargo:\n\
                   cargo install ruff"
                    .to_string()
            }
        }
    }

    fn get_go_instructions(os: OperatingSystem) -> String {
        match os {
            OperatingSystem::Windows => {
                "To install Go (which includes gofmt) on Windows:\n\n\
                 Option 1 - Chocolatey:\n\
                   choco install golang\n\n\
                 Option 2 - Scoop:\n\
                   scoop install go\n\n\
                 Option 3 - Download from Go:\n\
                   https://go.dev/dl/"
                    .to_string()
            }
            OperatingSystem::MacOS => {
                "To install Go (which includes gofmt) on macOS:\n\n\
                 Option 1 - Homebrew:\n\
                   brew install go\n\n\
                 Option 2 - Download from Go:\n\
                   https://go.dev/dl/"
                    .to_string()
            }
            OperatingSystem::Linux => {
                "To install Go (which includes gofmt) on Linux:\n\n\
                 Debian/Ubuntu:\n\
                   sudo apt-get install golang\n\n\
                 Fedora/RHEL:\n\
                   sudo dnf install golang\n\n\
                 Arch Linux:\n\
                   sudo pacman -S go\n\n\
                 Or download from:\n\
                   https://go.dev/dl/"
                    .to_string()
            }
        }
    }

    /// Run an external tool and capture its output
    ///
    /// # Arguments
    /// * `tool_path` - Path to the tool executable
    /// * `args` - Arguments to pass to the tool
    /// * `input` - Optional input to pass via stdin
    ///
    /// # Returns
    /// * `Ok((stdout, stderr))` - Tool output
    /// * `Err(String)` - Execution failed
    pub fn run_tool(
        tool_path: &Path,
        args: &[&str],
        input: Option<&str>,
    ) -> Result<(String, String), String> {
        use std::io::Write;
        use std::process::Stdio;

        let mut cmd = Command::new(tool_path);
        cmd.args(args);

        if input.is_some() {
            cmd.stdin(Stdio::piped());
        }
        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::piped());

        let mut child = cmd.spawn().map_err(|e| format!("Failed to spawn {}: {}", tool_path.display(), e))?;

        if let Some(input_str) = input {
            if let Some(mut stdin) = child.stdin.take() {
                stdin
                    .write_all(input_str.as_bytes())
                    .map_err(|e| format!("Failed to write to stdin: {}", e))?;
            }
        }

        let output = child
            .wait_with_output()
            .map_err(|e| format!("Failed to wait for {}: {}", tool_path.display(), e))?;

        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();

        Ok((stdout, stderr))
    }

    /// Run an external tool and check for success
    ///
    /// # Arguments
    /// * `tool_path` - Path to the tool executable
    /// * `args` - Arguments to pass to the tool
    /// * `input` - Optional input to pass via stdin
    ///
    /// # Returns
    /// * `Ok(stdout)` - Tool succeeded, returns stdout
    /// * `Err(stderr)` - Tool failed, returns stderr
    pub fn run_tool_checked(
        tool_path: &Path,
        args: &[&str],
        input: Option<&str>,
    ) -> Result<String, String> {
        use std::io::Write;
        use std::process::Stdio;

        let mut cmd = Command::new(tool_path);
        cmd.args(args);

        if input.is_some() {
            cmd.stdin(Stdio::piped());
        }
        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::piped());

        let mut child = cmd.spawn().map_err(|e| format!("Failed to spawn {}: {}", tool_path.display(), e))?;

        if let Some(input_str) = input {
            if let Some(mut stdin) = child.stdin.take() {
                stdin
                    .write_all(input_str.as_bytes())
                    .map_err(|e| format!("Failed to write to stdin: {}", e))?;
            }
        }

        let output = child
            .wait_with_output()
            .map_err(|e| format!("Failed to wait for {}: {}", tool_path.display(), e))?;

        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).to_string())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).to_string())
        }
    }

    /// Find a config file by walking up the directory tree
    ///
    /// # Arguments
    /// * `start_path` - Path to start searching from
    /// * `config_names` - List of config file names to look for
    ///
    /// # Returns
    /// * `Some(PathBuf)` - Path to the config file if found
    /// * `None` - No config file found
    pub fn find_config_file(start_path: &Path, config_names: &[&str]) -> Option<PathBuf> {
        let mut current = if start_path.is_file() {
            start_path.parent()?
        } else {
            start_path
        };

        loop {
            for name in config_names {
                let config_path = current.join(name);
                if config_path.exists() && config_path.is_file() {
                    return Some(config_path);
                }
            }

            match current.parent() {
                Some(parent) => current = parent,
                None => break,
            }
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_operating_system_detect() {
        let os = OperatingSystem::detect();
        // Just verify it returns a valid value
        assert!(matches!(
            os,
            OperatingSystem::Windows | OperatingSystem::MacOS | OperatingSystem::Linux
        ));
    }

    #[test]
    fn test_install_error_new() {
        let err = InstallError::new("test-tool", "test message", "test instructions");
        assert_eq!(err.tool, "test-tool");
        assert_eq!(err.message, "test message");
        assert_eq!(err.instructions, "test instructions");
    }

    #[test]
    fn test_install_error_display() {
        let err = InstallError::new("test-tool", "test message", "test instructions");
        let display = format!("{}", err);
        assert!(display.contains("test-tool"));
        assert!(display.contains("test message"));
    }

    #[test]
    fn test_install_error_to_diagnostic() {
        let err = InstallError::new("test-tool", "test message", "test instructions");
        let diag = err.to_diagnostic("test.py");
        assert_eq!(diag.file_path, "test.py");
        assert!(diag.message.contains("test-tool"));
        assert!(diag.message.contains("test message"));
        assert!(diag.message.contains("test instructions"));
    }

    #[test]
    fn test_get_install_instructions_clang() {
        let instructions = ExternalToolManager::get_install_instructions("clang-format");
        assert!(!instructions.is_empty());
        // Should contain some installation guidance
        assert!(
            instructions.contains("install") || instructions.contains("download"),
            "Instructions should contain installation guidance"
        );
    }

    #[test]
    fn test_get_install_instructions_rust() {
        let instructions = ExternalToolManager::get_install_instructions("rustfmt");
        assert!(instructions.contains("rustup"));
    }

    #[test]
    fn test_get_install_instructions_ktlint() {
        let instructions = ExternalToolManager::get_install_instructions("ktlint");
        assert!(!instructions.is_empty());
    }

    #[test]
    fn test_get_install_instructions_unknown() {
        let instructions = ExternalToolManager::get_install_instructions("unknown-tool");
        assert!(instructions.contains("manually"));
    }

    #[test]
    fn test_find_config_file_not_found() {
        let result = ExternalToolManager::find_config_file(
            Path::new("/nonexistent/path"),
            &[".nonexistent-config"],
        );
        assert!(result.is_none());
    }

    #[test]
    fn test_package_manager_new() {
        let pm = PackageManager::new("test", PathBuf::from("/usr/bin/test"));
        assert_eq!(pm.name, "test");
        assert_eq!(pm.path, PathBuf::from("/usr/bin/test"));
    }

    #[test]
    fn test_chocolatey_package_mapping() {
        assert_eq!(
            ExternalToolManager::get_chocolatey_package("clang-format"),
            Some("llvm".to_string())
        );
        assert_eq!(
            ExternalToolManager::get_chocolatey_package("ktlint"),
            Some("ktlint".to_string())
        );
        assert_eq!(
            ExternalToolManager::get_chocolatey_package("unknown"),
            None
        );
    }

    #[test]
    fn test_homebrew_package_mapping() {
        assert_eq!(
            ExternalToolManager::get_homebrew_package("clang-format"),
            Some("llvm".to_string())
        );
        assert_eq!(
            ExternalToolManager::get_homebrew_package("ktlint"),
            Some("ktlint".to_string())
        );
    }

    #[test]
    fn test_apt_package_mapping() {
        assert_eq!(
            ExternalToolManager::get_apt_package("clang-format"),
            Some("clang-format".to_string())
        );
        assert_eq!(
            ExternalToolManager::get_apt_package("clang-tidy"),
            Some("clang-tidy".to_string())
        );
        assert_eq!(ExternalToolManager::get_apt_package("ktlint"), None);
    }
}
