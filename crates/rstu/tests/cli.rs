// SPDX-FileCopyrightText: 2026 Jochen Schmaehling <tostmann1@web.de>
//
// SPDX-License-Identifier: MIT

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

fn run_rstu(args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_rstu"))
        .args(args)
        .output()
        .expect("failed to run rstu binary");

    assert!(
        output.status.success(),
        "command failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    String::from_utf8(output.stdout)
        .expect("stdout should be valid UTF-8")
        .trim()
        .to_string()
}

fn write_rst_fixture(name: &str, contents: &str) -> PathBuf {
    let file_path = std::env::temp_dir().join(format!("rstu-{name}-{}.rst", std::process::id()));
    std::fs::write(&file_path, contents).expect("failed to write rst fixture");
    file_path
}

fn check_stdin(input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_rstu"))
        .args(["check", "-", "--output", "json"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to run rstu");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

/// GIVEN stdin containing a relative indent and unclosed inline markup
/// WHEN running `rstu check - --output json`
/// THEN the JSON reports a warning and fatal error and the command exits with status 1
#[test]
fn check_reads_stdin_and_reports_warnings_and_fatal_error() {
    let output = check_stdin("paragraph\n `unclosed");
    assert_eq!(output.status.code(), Some(1));
    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let diagnostics = result["diagnostics"].as_array().unwrap();
    assert!(diagnostics
        .iter()
        .any(|d| d["severity"] == "warning" && d["code"] == "W001"));
    let error = diagnostics
        .iter()
        .find(|d| d["severity"] == "error")
        .unwrap();
    assert_eq!(error["code"], "E006");
    assert!(error["message"].as_str().is_some_and(|s| !s.is_empty()));
    assert!(error["pos_start"]["line"].as_u64().is_some());
    assert!(error["pos_start"]["column"].as_u64().is_some());
    assert!(error["pos_end"]["line"].as_u64().is_some());
    assert!(error["pos_end"]["column"].as_u64().is_some());
}

/// GIVEN valid rst on stdin
/// WHEN running `rstu check - --output json`
/// THEN the command succeeds and reports no diagnostics
#[test]
fn check_reports_no_diagnostics_for_valid_stdin() {
    let output = check_stdin("Hello\n");
    assert!(output.status.success());
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap(),
        serde_json::json!({ "diagnostics": [] })
    );
}

/// GIVEN an rst file with unclosed inline markup
/// WHEN checking the file as JSON and then checking it again after removing it
/// THEN the first check reports a parser error and the second reports a read error
#[test]
fn check_reads_file_and_reports_read_errors() {
    let path = write_rst_fixture("check", "`unclosed");
    let output = Command::new(env!("CARGO_BIN_EXE_rstu"))
        .args(["check", path.to_str().unwrap(), "--output", "json"])
        .output()
        .unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(output.status.code(), Some(1));
    let result: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["diagnostics"][0]["code"], "E006");

    let missing = Command::new(env!("CARGO_BIN_EXE_rstu"))
        .args(["check", path.to_str().unwrap(), "--output", "json"])
        .output()
        .unwrap();
    assert_eq!(missing.status.code(), Some(2));
    assert!(missing.stdout.is_empty());
    assert!(String::from_utf8_lossy(&missing.stderr).contains("cannot read"));
}

/// GIVEN a file argument without an output option
/// WHEN running `rstu format`
/// THEN the command prints the file and a `none` output option
#[test]
fn format_without_output_prints_none() {
    let stdout = run_rstu(&["format", "sample.rst"]);
    assert_eq!(
        stdout,
        "Subcommand format, option file=sample.rst, output=none"
    );
}

/// GIVEN a file argument and the JSON output option
/// WHEN running `rstu format`
/// THEN the command prints the file and the `json` output option
#[test]
fn format_with_json_output_prints_option_value() {
    let stdout = run_rstu(&["format", "sample.rst", "--output", "json"]);
    assert_eq!(
        stdout,
        "Subcommand format, option file=sample.rst, output=json"
    );
}

/// GIVEN an rst file containing a single paragraph
/// WHEN running `rstu convert <file>`
/// THEN the AST is written as JSON to stdout
#[test]
fn convert_prints_ast_as_json_by_default() {
    let file_path = write_rst_fixture("convert-json", "Hello\n");

    let stdout = run_rstu(&[
        "convert",
        file_path.to_str().expect("fixture path should be UTF-8"),
    ]);

    let _ = std::fs::remove_file(&file_path);
    assert_eq!(
        stdout,
        r#"{"class":"Document","children":[{"class":"Paragraph","children":[{"class":"PlainText","attributes":{"text":"Hello\n"}}]}]}"#
    );
}

/// GIVEN an rst file containing a single paragraph
/// WHEN running `rstu convert <file> -o yaml`
/// THEN the AST is written as YAML to stdout
#[test]
fn convert_prints_ast_as_yaml_when_requested() {
    let file_path = write_rst_fixture("convert-yaml", "Hello\n");

    let stdout = run_rstu(&[
        "convert",
        file_path.to_str().expect("fixture path should be UTF-8"),
        "-o",
        "yaml",
    ]);

    let _ = std::fs::remove_file(&file_path);
    assert_eq!(
        stdout,
        "class: Document\nchildren:\n- class: Paragraph\n  children:\n  - class: PlainText\n    attributes:\n      text: |\n        Hello"
    );
}

/// GIVEN an unsupported output format
/// WHEN running `rstu convert` with that format
/// THEN the command fails and reports an invalid value
#[test]
fn convert_rst_writes_exact_output_without_adding_a_newline() {
    for (name, input) in [
        ("rst-no-newline", "Hello *world*."),
        ("rst-newline", "Hello *world*.\n"),
        ("rst-empty", ""),
    ] {
        let file_path = write_rst_fixture(name, input);
        let output = Command::new(env!("CARGO_BIN_EXE_rstu"))
            .args(["convert", file_path.to_str().unwrap(), "-o", "rst"])
            .output()
            .expect("failed to run rstu binary");
        std::fs::remove_file(file_path).unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(output.stdout, input.as_bytes());
    }
}

#[test]
fn convert_rst_rejects_yaml_only_option() {
    let output = Command::new(env!("CARGO_BIN_EXE_rstu"))
        .args([
            "convert",
            "missing.rst",
            "-o",
            "rst",
            "--prefer-block-scalars",
            "true",
        ])
        .output()
        .expect("failed to run rstu binary");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("requires --output yaml"));
}

#[test]
fn convert_rejects_unsupported_output_formats() {
    let output = Command::new(env!("CARGO_BIN_EXE_rstu"))
        .args(["convert", "missing.rst", "-o", "toml"])
        .output()
        .expect("failed to run rstu binary");

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("invalid value"));
}

/// GIVEN an rst file containing a single paragraph
/// WHEN running `rstu convert <file>` with and without `--debug`
/// THEN progress lines appear on stderr only when `--debug` is given
#[test]
fn debug_flag_logs_parse_progress_to_stderr() {
    let file_path = write_rst_fixture("convert-debug", "Hello\n");
    let path = file_path.to_str().expect("fixture path should be UTF-8");

    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_rstu"))
            .args(args)
            .output()
            .expect("failed to run rstu binary")
    };
    let quiet = run(&["convert", path]);
    let debug = run(&["--debug", "convert", path]);

    let _ = std::fs::remove_file(&file_path);
    assert!(quiet.stderr.is_empty());
    assert!(String::from_utf8_lossy(&debug.stderr).contains("(1/"));
    assert_eq!(quiet.stdout, debug.stdout);
}
