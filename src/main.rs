#![deny(unused_must_use)]

/// Entrypoint for the `weigh` CLI tool.
///
/// Parses arguments with `clap`, scans the target directory, and displays
/// the results in a formatted table (or JSON).

mod output;
mod scanner;
mod types;

use anyhow::{Context, Result};
use clap::Parser;
use std::path::Path;

fn main() -> Result<()> {
    let args = types::Args::parse();

    // Parse threshold if provided
    let threshold_bytes = if let Some(ref threshold_str) = args.threshold {
        scanner::parse_threshold(threshold_str)
            .with_context(|| format!("Invalid threshold value: '{}'", threshold_str))?
    } else {
        0
    };

    // Resolve the path
    let path = Path::new(&args.path);
    let canonical_path = path
        .canonicalize()
        .with_context(|| format!("Cannot access path: {}", args.path))?;

    // Scan the directory
    let entries = scanner::scan_directory(&canonical_path, args.depth)
        .with_context(|| format!("Failed to scan directory: {}", canonical_path.display()))?;

    // Print results
    output::print_results(
        &entries,
        args.sort,
        threshold_bytes,
        args.json,
        !args.no_color,
        args.dev_mode,
    );

    Ok(())
}
