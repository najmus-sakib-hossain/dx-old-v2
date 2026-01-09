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
