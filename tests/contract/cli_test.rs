//! CLI contract tests

use assert_cmd::Command;
use predicates::prelude::*;

fn socrawler_cmd() -> Command {
    Command::cargo_bin("socrawler").unwrap()
}

#[test]
fn test_help_output() {
    socrawler_cmd()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("M3U8"))
        .stdout(predicate::str::contains("--output"))
        .stdout(predicate::str::contains("--concurrency"))
        .stdout(predicate::str::contains("--header"))
        .stdout(predicate::str::contains("--quiet"))
        .stdout(predicate::str::contains("--quality"))
        .stdout(predicate::str::contains("--overwrite"))
        .stdout(predicate::str::contains("--no-resume"))
        .stdout(predicate::str::contains("--json"));
}

#[test]
fn test_version_output() {
    socrawler_cmd()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains("socrawler"))
        .stdout(predicate::str::contains("0.1.0"));
}

#[test]
fn test_missing_url_argument() {
    socrawler_cmd()
        .assert()
        .failure()
        .stderr(predicate::str::contains("required"));
}

#[test]
fn test_invalid_concurrency_too_high() {
    socrawler_cmd()
        .args(["https://example.com/video.m3u8", "-c", "100"])
        .assert()
        .failure();
}

#[test]
fn test_invalid_concurrency_zero() {
    socrawler_cmd()
        .args(["https://example.com/video.m3u8", "-c", "0"])
        .assert()
        .failure();
}

#[test]
fn test_exit_code_network_error() {
    // Invalid URL should result in network error
    socrawler_cmd()
        .args(["https://invalid.nonexistent.url/video.m3u8", "--json"])
        .assert()
        .failure()
        .code(3); // NETWORK_ERROR = 3
}

// Note: These tests require the binary to be built
// Run with: cargo test --test cli_test
