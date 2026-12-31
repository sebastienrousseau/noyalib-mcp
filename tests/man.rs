// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) 2026 Noyalib. All rights reserved.

//! The manual page `man/noyalib-mcp.1` says what the program does.
//!
//! `noyalib-mcp` reads its own arguments, so nothing can generate the page. These
//! tests compare it with `noyalib-mcp --help`, both ways.

#![allow(missing_docs)]

use std::collections::BTreeSet;
use std::process::Command;

const PAGE: &str = include_str!("../docs/noyalib-mcp.1");

/// Runs `noyalib-mcp` and returns what it prints; it must end with 0 and be
/// silent on the standard error.
fn stdout_of(args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_noyalib-mcp"))
        .args(args)
        .output()
        .expect("noyalib-mcp should run");
    assert!(out.status.success(), "noyalib-mcp {args:?}: {out:?}");
    assert!(out.stderr.is_empty(), "noyalib-mcp {args:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap()
}

/// The options that the help text lists, each as it is written there,
/// such as `--port <number>`.
fn listed_in_help(help: &str) -> BTreeSet<String> {
    help.lines()
        .filter_map(|line| line.strip_prefix("  --"))
        .filter_map(|line| line.split("  ").next())
        .map(|option| format!("--{option}"))
        .collect()
}

/// The lines of one section of the page.
fn section(name: &str) -> Vec<&'static str> {
    PAGE.lines()
        .skip_while(|line| *line != format!(".SH {name}"))
        .skip(1)
        .take_while(|line| !line.starts_with(".SH "))
        .collect()
}

/// The options that the page lists: the line after each `.TP`, without
/// its fonts.
fn listed_in_page() -> BTreeSet<String> {
    section("OPTIONS")
        .windows(2)
        .filter(|pair| pair[0] == ".TP")
        .map(|pair| plain(pair[1]))
        .collect()
}

/// A line of the page without its fonts and escapes.
fn plain(line: &str) -> String {
    line.replace("\\fB", "")
        .replace("\\fI", "")
        .replace("\\fR", "")
        .replace("\\-", "-")
        .replace("\\(ga", "`")
}

#[test]
fn page_and_help_list_the_same() {
    let help = listed_in_help(&stdout_of(&["--help"]));
    assert!(help.contains("--port <number>"), "help was: {help:?}");
    assert_eq!(listed_in_page(), help);
}

#[test]
fn page_names_the_version_of_the_program() {
    let version = stdout_of(&["--version"]);
    assert_eq!(
        version,
        format!("noyalib-mcp {}\n", env!("CARGO_PKG_VERSION"))
    );
    let title = PAGE.lines().find(|l| l.starts_with(".TH ")).unwrap();
    assert!(
        title.contains(&format!("\"{}\"", version.trim_end())),
        "title was: {title}"
    );
}
