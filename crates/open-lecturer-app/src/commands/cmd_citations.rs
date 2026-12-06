//! `open-lecturer-core citations` — deterministic citation integrity for a
//! manuscript workspace.
//!
//! Read-only and offline: it walks the workspace for `.tex`/`.md`/`.bib` files
//! and reports keys that are cited but undefined, and entries that are defined
//! but never cited. Agents run it before compiling; the JSON is the contract.

use std::path::PathBuf;
use std::process::ExitCode;

use serde_json::json;

use crate::cli::{CitationsArgs, CitationsCommand};

pub(crate) fn run_citations(args: CitationsArgs) -> ExitCode {
    match args.command {
        CitationsCommand::Check { workspace } => check(workspace),
    }
}

fn check(workspace: Option<PathBuf>) -> ExitCode {
    let root = match workspace {
        Some(path) => path,
        None => match std::env::current_dir() {
            Ok(path) => path,
            Err(error) => {
                eprintln!("citations: could not resolve the current directory: {error}");
                return ExitCode::FAILURE;
            }
        },
    };

    if !root.is_dir() {
        eprintln!("citations: workspace is not a directory: {}", root.display());
        return ExitCode::FAILURE;
    }

    let report = open_lecturer_project::citations::scan("", &root);
    let payload = json!({
        "ok": report.missing.is_empty(),
        "workspace": root.to_string_lossy(),
        "filesScanned": report.files_scanned,
        "bibFiles": report.bib_files,
        "missing": report.missing,
        "unused": report.unused,
        "keys": report.keys,
    });

    match serde_json::to_string_pretty(&payload) {
        Ok(text) => {
            println!("{text}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("citations: could not serialize the report: {error}");
            ExitCode::FAILURE
        }
    }
}
