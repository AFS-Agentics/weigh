/// Output formatting: table, JSON, and ANSI-colored output.
use crate::types::{DirEntry, SortBy};
use colored::*;

/// Format and print the scan results.
pub fn print_results(
    entries: &[DirEntry],
    sort_by: SortBy,
    threshold_bytes: u64,
    use_json: bool,
    use_color: bool,
    dev_mode: bool,
) {
    if use_json {
        print_json(entries, threshold_bytes);
        return;
    }

    if !use_color {
        colored::control::set_override(false);
    }

    let mut filtered: Vec<&DirEntry> = entries
        .iter()
        .filter(|e| e.size >= threshold_bytes)
        .collect();

    // Sort
    match sort_by {
        SortBy::Name => filtered.sort_by(|a, b| a.path.cmp(&b.path)),
        SortBy::Size => filtered.sort_by(|a, b| b.size.cmp(&a.size)),
        SortBy::Count => filtered.sort_by(|a, b| b.file_count.cmp(&a.file_count)),
    }

    // Dev mode: push package-manager dirs to the top
    if dev_mode {
        filtered.sort_by(|a, b| {
            let a_pkg = a.is_package_manager_dir;
            let b_pkg = b.is_package_manager_dir;
            b_pkg.cmp(&a_pkg).then_with(|| b.size.cmp(&a.size))
        });
    }

    // Find the total from the "." entry's grand_total (computed recursively)
    let total_size = entries
        .iter()
        .find(|e| e.path == ".")
        .map(|e| e.grand_total)
        .unwrap_or(0);

    print_header(total_size, use_color);

    for entry in &filtered {
        if entry.path == "." {
            continue; // Skip the root entry in listing
        }
        print_entry(entry, total_size, use_color);
    }
}

/// Print a header row.
fn print_header(total_size: u64, use_color: bool) {
    let total_hr = humansize::format_size(total_size, humansize::BINARY);
    if use_color {
        println!(
            "{}",
            format!("Total: {} across all items", total_hr.cyan().bold())
        );
        println!("{}", "─".repeat(80).dimmed());
        println!(
            "{:6} {:>12} {:>10} {:>8}  {}",
            "SIZE".bold(),
            "HUMAN".bold(),
            "FILES".bold(),
            "%".bold(),
            "PATH".bold()
        );
        println!("{}", "─".repeat(80).dimmed());
    } else {
        println!("Total: {} across all items", total_hr);
        println!("{}", "─".repeat(80));
        println!("{:6} {:>12} {:>10} {:>8}  {}", "SIZE", "HUMAN", "FILES", "%", "PATH");
        println!("{}", "─".repeat(80));
    }
}

/// Print a single entry with optional color formatting.
fn print_entry(entry: &DirEntry, total_size: u64, use_color: bool) {
    let bar = make_size_bar(entry.size, total_size, 20);
    let pct = if total_size > 0 {
        (entry.size as f64 / total_size as f64) * 100.0
    } else {
        0.0
    };

    let size_str = entry.size.to_string();
    let human_str = &entry.human_size;
    let file_str = entry.file_count.to_string();
    let pct_str = format!("{:.1}%", pct);

    let path_str = if use_color {
        if entry.is_package_manager_dir {
            format!("{}", entry.path.yellow().bold())
        } else {
            entry.path.clone()
        }
    } else {
        entry.path.clone()
    };

    if use_color {
        let colored_size = color_by_size(&size_str, entry.size);
        let colored_human = color_by_size(human_str, entry.size);
        let colored_bar = color_bar(&bar, entry.size);

        println!(
            "{:>6} {:>12} {:>10} {:>8}  {} {}",
            colored_size, colored_human, file_str, pct_str, colored_bar, path_str
        );
    } else {
        println!(
            "{:>6} {:>12} {:>10} {:>8}  {} {}",
            size_str, human_str, file_str, pct_str, bar, path_str
        );
    }
}

/// Print results as JSON.
fn print_json(entries: &[DirEntry], threshold_bytes: u64) {
    let filtered: Vec<&DirEntry> = entries
        .iter()
        .filter(|e| e.size >= threshold_bytes)
        .filter(|e| e.path != ".")
        .collect();

    // Build a serializable structure
    let output = JsonOutput {
        entries: filtered
            .iter()
            .map(|e| JsonEntry {
                path: e.path.clone(),
                size: e.size,
                human_size: e.human_size.clone(),
                file_count: e.file_count,
                percentage: e.percentage,
                is_package_manager_dir: e.is_package_manager_dir,
            })
            .collect(),
        total_entries: filtered.len(),
    };

    match serde_json::to_string_pretty(&output) {
        Ok(json) => println!("{}", json),
        Err(e) => eprintln!("Error serializing output: {}", e),
    }
}

#[derive(serde::Serialize)]
struct JsonOutput {
    entries: Vec<JsonEntry>,
    total_entries: usize,
}

#[derive(serde::Serialize)]
struct JsonEntry {
    path: String,
    size: u64,
    human_size: String,
    file_count: u64,
    percentage: f64,
    is_package_manager_dir: bool,
}

/// Create a simple ASCII bar proportional to size.
fn make_size_bar(size: u64, total: u64, width: usize) -> String {
    if total == 0 || size == 0 {
        return " ".repeat(width);
    }
    let ratio = size as f64 / total as f64;
    let filled = ((ratio * width as f64).round() as usize).min(width);
    let empty = width.saturating_sub(filled);

    let bar_chars = "█".repeat(filled) + &"░".repeat(empty);
    bar_chars
}

/// Color the size value based on severity.
fn color_by_size(text: &str, size: u64) -> colored::ColoredString {
    match size {
        s if s >= 1_000_000_000 => text.red().bold(),     // >= 1 GB
        s if s >= 100_000_000 => text.yellow().bold(),    // >= 100 MB
        s if s >= 10_000_000 => text.yellow(),            // >= 10 MB
        s if s >= 1_000_000 => text.cyan(),               // >= 1 MB
        s if s >= 100_000 => text.blue(),                 // >= 100 KB
        _ => text.normal(),                               // < 100 KB
    }
}

/// Color the bar based on size severity.
fn color_bar(bar: &str, size: u64) -> colored::ColoredString {
    match size {
        s if s >= 1_000_000_000 => bar.red().bold(),
        s if s >= 100_000_000 => bar.yellow().bold(),
        s if s >= 10_000_000 => bar.yellow(),
        s if s >= 1_000_000 => bar.cyan(),
        s if s >= 100_000 => bar.blue(),
        _ => bar.normal(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn make_test_entry(path: &str, size: u64, file_count: u64, total: u64) -> DirEntry {
        DirEntry::new(
            path.to_string(),
            PathBuf::from(path),
            size,
            file_count,
            total,
            1,
        )
    }

    #[test]
    fn test_make_size_bar() {
        let bar = make_size_bar(500, 1000, 10);
        assert_eq!(bar.chars().count(), 10, "Bar should have 10 characters");
        assert!(bar.contains('█'));
        assert!(bar.contains('░'));
    }

    #[test]
    fn test_make_size_bar_zero_total() {
        let bar = make_size_bar(500, 0, 10);
        assert_eq!(bar, "          ");
    }

    #[test]
    fn test_make_size_bar_zero_size() {
        let bar = make_size_bar(0, 1000, 10);
        assert_eq!(bar, "          ");
    }

    #[test]
    fn test_color_by_size() {
        // Just ensure these don't panic
        let _ = color_by_size("test", 1_000_000_000);
        let _ = color_by_size("test", 100_000_000);
        let _ = color_by_size("test", 10_000_000);
        let _ = color_by_size("test", 1_000_000);
        let _ = color_by_size("test", 100_000);
        let _ = color_by_size("test", 1_000);
        let _ = color_by_size("test", 0);
    }

    #[test]
    fn test_sort_by_name() {
        let total = 1000;
        let entries = vec![
            make_test_entry("zeta", 300, 5, total),
            make_test_entry("alpha", 100, 3, total),
            make_test_entry("beta", 200, 4, total),
        ];

        let mut sorted = entries.clone();
        sorted.sort_by(|a, b| a.path.cmp(&b.path));
        assert_eq!(sorted[0].path, "alpha");
        assert_eq!(sorted[1].path, "beta");
        assert_eq!(sorted[2].path, "zeta");
    }

    #[test]
    fn test_sort_by_size() {
        let total = 1000;
        let entries = vec![
            make_test_entry("a", 300, 5, total),
            make_test_entry("b", 100, 3, total),
            make_test_entry("c", 200, 4, total),
        ];

        let mut sorted = entries.clone();
        sorted.sort_by(|a, b| b.size.cmp(&a.size));
        assert_eq!(sorted[0].size, 300);
        assert_eq!(sorted[1].size, 200);
        assert_eq!(sorted[2].size, 100);
    }

    #[test]
    fn test_filter_by_threshold() {
        let total = 1000;
        let entries = vec![
            make_test_entry("a", 300, 5, total),
            make_test_entry("b", 50, 3, total),
            make_test_entry("c", 200, 4, total),
        ];

        let threshold = 100;
        let filtered: Vec<&DirEntry> = entries.iter().filter(|e| e.size >= threshold).collect();
        assert_eq!(filtered.len(), 2);
        assert!(filtered.iter().all(|e| e.size >= threshold));
    }

    #[test]
    fn test_dev_mode_sorting() {
        let total = 1000;
        let entries = vec![
            make_test_entry("node_modules", 500, 10, total),
            make_test_entry("src", 100, 5, total),
            make_test_entry("target", 300, 8, total),
        ];

        // Dev mode: package manager dirs first (already flagged in DirEntry creation)
        let node = &entries[0];
        assert!(node.is_package_manager_dir);
        let target = &entries[2];
        assert!(target.is_package_manager_dir);
        let src = &entries[1];
        assert!(!src.is_package_manager_dir);
    }
}
