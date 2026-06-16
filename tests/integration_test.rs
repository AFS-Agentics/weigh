/// Integration tests for the `weigh` CLI tool.
///
/// These tests invoke the binary with various arguments and verify the output.

use std::process::Command;
use std::str;

/// Helper to run `weigh` with given arguments and return stdout/stderr.
fn run_weigh(args: &[&str]) -> (String, String, bool) {
    let output = Command::new("cargo")
        .args(["run", "--"])
        .args(args)
        .output()
        .expect("Failed to execute cargo run");

    let stdout = str::from_utf8(&output.stdout).unwrap_or("").to_string();
    let stderr = str::from_utf8(&output.stderr).unwrap_or("").to_string();
    let success = output.status.success();

    (stdout, stderr, success)
}

#[test]
fn test_help_output() {
    let (stdout, stderr, success) = run_weigh(&["--help"]);
    assert!(success, "Help should exit successfully");
    assert!(
        stdout.contains("weigh") || stdout.contains("disk usage"),
        "Help should mention weigh or disk usage"
    );
    eprintln!("Help test stderr: {}", stderr);
}

#[test]
fn test_version_output() {
    let (stdout, _stderr, success) = run_weigh(&["--version"]);
    assert!(success, "Version should exit successfully");
    assert!(
        stdout.contains("1.0.0"),
        "Version should contain 1.0.0"
    );
}

#[test]
fn test_scan_current_directory() {
    let (stdout, stderr, success) = run_weigh(&["."]);
    assert!(success, "Scan should succeed");
    assert!(
        stdout.contains("Total:"),
        "Output should contain 'Total:'"
    );
    assert!(
        stdout.contains("Cargo.toml") || stdout.contains(".gitignore"),
        "Output should contain known files in the project"
    );
    eprintln!("Scan test stderr: {}", stderr);
}

#[test]
fn test_scan_with_depth() {
    let (_stdout, _stderr, success) = run_weigh(&[".", "--depth", "0"]);
    assert!(success, "Scan with depth 0 should succeed");
}

#[test]
fn test_json_output() {
    let (stdout, _stderr, success) = run_weigh(&[".", "--json"]);
    assert!(success, "JSON scan should succeed");
    assert!(
        stdout.starts_with("{"),
        "JSON output should start with '{{'"
    );
    // Verify it parses as JSON
    let parsed: serde_json::Value = serde_json::from_str(&stdout)
        .expect("Output should be valid JSON");
    assert!(
        parsed.get("entries").is_some(),
        "JSON should have 'entries' field"
    );
    assert!(
        parsed.get("total_entries").is_some(),
        "JSON should have 'total_entries' field"
    );
}

#[test]
fn test_threshold_filter() {
    // Use a very high threshold that should exclude everything
    let (stdout, stderr, success) = run_weigh(&[".", "--threshold", "1TB"]);
    assert!(success, "Scan with threshold should succeed");
    // The output should only have header and no entries
    // (the root '.' entry will be filtered from display but not from collection)
    let lines: Vec<&str> = stdout.lines().collect();
    // Should have at least header lines
    assert!(!lines.is_empty(), "Should have some output");
    eprintln!("Threshold test stderr: {}", stderr);
}

#[test]
fn test_sort_by_name() {
    let (stdout, _stderr, success) = run_weigh(&[".", "--sort", "name"]);
    assert!(success, "Sort by name should succeed");
    assert!(
        stdout.contains("Total:"),
        "Output should contain 'Total:'"
    );
}

#[test]
fn test_sort_by_count() {
    let (stdout, _stderr, success) = run_weigh(&[".", "--sort", "count"]);
    assert!(success, "Sort by count should succeed");
    assert!(
        stdout.contains("Total:"),
        "Output should contain 'Total:'"
    );
}

#[test]
fn test_no_color_flag() {
    let (stdout, _stderr, success) = run_weigh(&[".", "--no-color"]);
    assert!(success, "No-color scan should succeed");
    assert!(
        stdout.contains("Total:"),
        "Output should contain 'Total:'"
    );
}

#[test]
fn test_dev_mode_flag() {
    let (stdout, _stderr, success) = run_weigh(&[".", "--dev-mode"]);
    assert!(success, "Dev mode scan should succeed");
    assert!(
        stdout.contains("Total:"),
        "Output should contain 'Total:'"
    );
}

#[test]
fn test_nonexistent_path() {
    let (stdout, stderr, success) = run_weigh(&["/nonexistent_path_xyz_123"]);
    assert!(!success, "Should fail on nonexistent path");
    assert!(
        stderr.contains("error") || stderr.contains("Error"),
        "Stderr should contain an error message"
    );
    eprintln!("Nonexistent path test stdout: {}, stderr: {}", stdout, stderr);
}
