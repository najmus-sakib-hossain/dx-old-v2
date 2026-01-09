//! Integration tests for the DX CLI binary
//!
//! These tests verify CLI binary execution behavior including:
//! - --version flag
//! - --help flag
//! - Invalid command handling
//!
//! Run with: cargo test --test cli_integration_tests
//!
//! _Requirements: 6.4, 6.5_

use assert_cmd::Command;
use predicates::prelude::*;

/// Get a Command for the dx-cli binary
fn dx_cmd() -> Command {
    Command::cargo_bin("dx-cli").unwrap()
}

/// Test that --version flag outputs version information
/// _Requirements: 6.4_
#[test]
fn test_version_flag() {
    let mut cmd = dx_cmd();
    cmd.arg("--version").assert().success().stdout(predicate::str::contains("dx"));
}

/// Test that version subcommand outputs detailed version information
/// _Requirements: 6.4_
#[test]
fn test_version_subcommand() {
    let mut cmd = dx_cmd();
    cmd.arg("version")
        .assert()
        .success()
        .stdout(predicate::str::contains("DX CLI"))
        .stdout(predicate::str::contains("Components"));
}

/// Test that --help flag outputs help information
/// _Requirements: 6.4_
#[test]
fn test_help_flag() {
    let mut cmd = dx_cmd();
    cmd.arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("The Unified CLI for the DX ecosystem"))
        .stdout(predicate::str::contains("Usage:"))
        .stdout(predicate::str::contains("Commands:"));
}

/// Test that help subcommand works
/// _Requirements: 6.4_
#[test]
fn test_help_subcommand() {
    let mut cmd = dx_cmd();
    cmd.arg("help")
        .assert()
        .success()
        .stdout(predicate::str::contains("The Unified CLI for the DX ecosystem"));
}

/// Test that invalid command returns error
/// _Requirements: 6.5_
#[test]
fn test_invalid_command() {
    let mut cmd = dx_cmd();
    cmd.arg("nonexistent-command-xyz")
        .assert()
        .failure()
        .stderr(predicate::str::contains("error"));
}

/// Test that invalid flag returns error
/// _Requirements: 6.5_
#[test]
fn test_invalid_flag() {
    let mut cmd = dx_cmd();
    cmd.arg("--nonexistent-flag-xyz")
        .assert()
        .failure()
        .stderr(predicate::str::contains("error"));
}

/// Test that subcommand help works (forge --help)
/// _Requirements: 6.4_
#[test]
fn test_subcommand_help() {
    let mut cmd = dx_cmd();
    cmd.args(["forge", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Usage:"));
}

/// Test that --verbose flag is accepted globally
/// _Requirements: 6.4_
#[test]
fn test_verbose_flag_accepted() {
    let mut cmd = dx_cmd();
    cmd.args(["--verbose", "--help"]).assert().success();
}

/// Test that --quiet flag is accepted globally
/// _Requirements: 6.4_
#[test]
fn test_quiet_flag_accepted() {
    let mut cmd = dx_cmd();
    cmd.args(["--quiet", "--help"]).assert().success();
}

/// Test that -v short flag works for verbose
/// _Requirements: 6.4_
#[test]
fn test_verbose_short_flag() {
    let mut cmd = dx_cmd();
    cmd.args(["-v", "--help"]).assert().success();
}

/// Test that -q short flag works for quiet
/// _Requirements: 6.4_
#[test]
fn test_quiet_short_flag() {
    let mut cmd = dx_cmd();
    cmd.args(["-q", "--help"]).assert().success();
}


// ============================================================================
// Shell Completion Tests
// ============================================================================

/// Test that --generate-completion bash outputs valid bash completion script
/// _Requirements: 5.1_
#[test]
fn test_generate_completion_bash() {
    let mut cmd = dx_cmd();
    cmd.arg("--generate-completion")
        .arg("bash")
        .assert()
        .success()
        .stdout(predicate::str::contains("_dx()"))
        .stdout(predicate::str::contains("complete"));
}

/// Test that --generate-completion zsh outputs valid zsh completion script
/// _Requirements: 5.2_
#[test]
fn test_generate_completion_zsh() {
    let mut cmd = dx_cmd();
    cmd.arg("--generate-completion")
        .arg("zsh")
        .assert()
        .success()
        .stdout(predicate::str::contains("#compdef dx"))
        .stdout(predicate::str::contains("_dx"));
}

/// Test that --generate-completion fish outputs valid fish completion script
/// _Requirements: 5.3_
#[test]
fn test_generate_completion_fish() {
    let mut cmd = dx_cmd();
    cmd.arg("--generate-completion")
        .arg("fish")
        .assert()
        .success()
        .stdout(predicate::str::contains("complete"))
        .stdout(predicate::str::contains("-c dx"));
}

/// Test that --generate-completion powershell outputs valid PowerShell completion script
/// _Requirements: 5.4_
#[test]
fn test_generate_completion_powershell() {
    let mut cmd = dx_cmd();
    cmd.arg("--generate-completion")
        .arg("powershell")
        .assert()
        .success()
        .stdout(predicate::str::contains("Register-ArgumentCompleter"))
        .stdout(predicate::str::contains("dx"));
}

/// Test that --generate-completion with invalid shell returns error
/// _Requirements: 5.5_
#[test]
fn test_generate_completion_invalid_shell() {
    let mut cmd = dx_cmd();
    cmd.arg("--generate-completion")
        .arg("invalid-shell")
        .assert()
        .failure()
        .stderr(predicate::str::contains("error"));
}

/// Test that bash completion includes subcommands
/// _Requirements: 5.1_
#[test]
fn test_bash_completion_includes_subcommands() {
    let mut cmd = dx_cmd();
    cmd.arg("--generate-completion")
        .arg("bash")
        .assert()
        .success()
        .stdout(predicate::str::contains("forge"))
        .stdout(predicate::str::contains("tools"))
        .stdout(predicate::str::contains("branch"));
}
