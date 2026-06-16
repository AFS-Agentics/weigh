/// Directory walking and size computation.
///
/// Uses `walkdir` for recursive directory traversal and `rayon` for parallel
/// scanning of top-level subdirectories.

use crate::types::DirEntry;
use anyhow::{Context, Result};
use rayon::prelude::*;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// Scan a directory recursively, computing sizes for each entry up to `max_depth`.
///
/// Returns a sorted list of `DirEntry` items representing the contents of the
/// scanned directory at each depth level.
///
/// # Arguments
///
/// * `root` - Path to the directory to scan.
/// * `max_depth` - Maximum recursion depth (use `usize::MAX` for unlimited).
///
/// # Errors
///
/// Returns an error if the root path doesn't exist or can't be read.
pub fn scan_directory(root: &Path, max_depth: usize) -> Result<Vec<DirEntry>> {
    if !root.exists() {
        anyhow::bail!("Path does not exist: {}", root.display());
    }
    if !root.is_dir() {
        anyhow::bail!("Path is not a directory: {}", root.display());
    }

    let root = root
        .canonicalize()
        .with_context(|| format!("Failed to canonicalize path: {}", root.display()))?;

    // First, collect all immediate subdirectories (depth 1)
    let mut entries = Vec::new();

    let total_size = compute_total_size(&root, max_depth)?;

    if max_depth == 0 {
        // Just compute size of the root itself
        let size = compute_dir_size(&root)?;
        let count = count_files(&root)?;
        let entry = DirEntry::new(
            ".".to_string(),
            root.clone(),
            size,
            count,
            total_size,
            0,
        );
        entries.push(entry);
        return Ok(entries);
    }

    // Walk the root at depth 1 to get immediate children
    let children: Vec<PathBuf> = WalkDir::new(&root)
        .max_depth(1)
        .min_depth(1)
        .into_iter()
        .filter_map(|e| e.ok())
        .map(|e| e.path().to_path_buf())
        .collect();

    // Parallel iteration for computing sizes
    let child_entries: Vec<Result<DirEntry>> = children
        .par_iter()
        .map(|child_path| {
            compute_entry_for_path(child_path, &root, max_depth, total_size)
        })
        .collect();

    for result in child_entries {
        match result {
            Ok(entry) => entries.push(entry),
            Err(e) => {
                eprintln!("Warning: failed to scan entry: {}", e);
            }
        }
    }

    // Add the total for the root itself
    let root_size = compute_dir_size(&root)?;
    let file_count = count_files_recursive(&root, max_depth)?;
    entries.push(DirEntry::new(
        ".".to_string(),
        root,
        root_size,
        file_count,
        total_size,
        0,
    ));

    Ok(entries)
}

/// Compute the total size of all files under a root path.
fn compute_total_size(root: &Path, max_depth: usize) -> Result<u64> {
    let mut total = 0u64;

    let walker = if max_depth == usize::MAX {
        WalkDir::new(root)
    } else {
        WalkDir::new(root).max_depth(max_depth)
    };

    for entry in walker.into_iter().filter_map(|e| e.ok()) {
        if entry.file_type().is_file() {
            if let Ok(meta) = entry.metadata() {
                total += meta.len();
            }
        }
    }

    Ok(total)
}

/// Compute the total size of all files directly inside a directory (non-recursive).
pub fn compute_dir_size(dir: &Path) -> Result<u64> {
    let mut size = 0u64;

    for entry in WalkDir::new(dir)
        .max_depth(1)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        if entry.file_type().is_file() {
            if let Ok(meta) = entry.metadata() {
                size += meta.len();
            }
        }
    }

    Ok(size)
}

/// Count files recursively up to a given depth.
fn count_files_recursive(root: &Path, max_depth: usize) -> Result<u64> {
    let mut count = 0u64;

    let walker = if max_depth == usize::MAX {
        WalkDir::new(root)
    } else {
        WalkDir::new(root).max_depth(max_depth)
    };

    for entry in walker.into_iter().filter_map(|e| e.ok()) {
        if entry.file_type().is_file() {
            count += 1;
        }
    }

    Ok(count)
}

/// Count files at depth 1 only.
fn count_files(dir: &Path) -> Result<u64> {
    let mut count = 0u64;

    for entry in WalkDir::new(dir)
        .max_depth(1)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        if entry.file_type().is_file() {
            count += 1;
        }
    }

    Ok(count)
}

/// Compute a DirEntry for a given path, including recursive size computation.
fn compute_entry_for_path(
    child_path: &Path,
    root: &Path,
    max_depth: usize,
    total_size: u64,
) -> Result<DirEntry> {
    let meta = child_path
        .metadata()
        .with_context(|| format!("Failed to read metadata for: {}", child_path.display()))?;

    let relative = child_path
        .strip_prefix(root)
        .unwrap_or(child_path)
        .to_string_lossy()
        .to_string();

    let depth = child_path
        .strip_prefix(root)
        .map(|p| p.components().count())
        .unwrap_or(0);

    let (size, file_count) = if meta.is_dir() {
        let remaining_depth = if max_depth == usize::MAX {
            usize::MAX
        } else {
            max_depth.saturating_sub(depth)
        };

        let dir_size = compute_dir_size_recursive(child_path, remaining_depth)?;
        let fcount = count_files_recursive(child_path, remaining_depth)?;
        (dir_size, fcount)
    } else {
        (meta.len(), 1)
    };

    Ok(DirEntry::new(relative, child_path.to_path_buf(), size, file_count, total_size, depth))
}

/// Recursively compute the total size of a directory.
fn compute_dir_size_recursive(dir: &Path, max_depth: usize) -> Result<u64> {
    let mut size = 0u64;

    let walker = if max_depth == usize::MAX {
        WalkDir::new(dir)
    } else {
        WalkDir::new(dir).max_depth(max_depth)
    };

    for entry in walker.into_iter().filter_map(|e| e.ok()) {
        if entry.file_type().is_file() {
            if let Ok(meta) = entry.metadata() {
                size += meta.len();
            }
        }
    }

    Ok(size)
}

/// Parse a size string like "10MB", "1.5GB", "500KB" into bytes.
pub fn parse_threshold(s: &str) -> Result<u64> {
    let s = s.trim().to_lowercase();

    if s.is_empty() {
        anyhow::bail!("Empty size string");
    }

    let (value_str, unit) = if s.ends_with("kb") {
        (&s[..s.len() - 2], "kb")
    } else if s.ends_with("mb") {
        (&s[..s.len() - 2], "mb")
    } else if s.ends_with("gb") {
        (&s[..s.len() - 2], "gb")
    } else if s.ends_with("tb") {
        (&s[..s.len() - 2], "tb")
    } else if s.ends_with('b') {
        (&s[..s.len() - 1], "b")
    } else if s.ends_with('k') {
        (&s[..s.len() - 1], "kb")
    } else if s.ends_with('m') {
        (&s[..s.len() - 1], "mb")
    } else if s.ends_with('g') {
        (&s[..s.len() - 1], "gb")
    } else if s.ends_with('t') {
        (&s[..s.len() - 1], "tb")
    } else {
        (s.as_str(), "b")
    };

    let value: f64 = value_str
        .parse()
        .with_context(|| format!("Failed to parse numeric value from '{}'", s))?;

    let bytes = match unit {
        "b" => value,
        "kb" => value * 1024.0,
        "mb" => value * 1024.0 * 1024.0,
        "gb" => value * 1024.0 * 1024.0 * 1024.0,
        "tb" => value * 1024.0 * 1024.0 * 1024.0 * 1024.0,
        _ => anyhow::bail!("Unknown unit '{}' in size string '{}'", unit, s),
    };

    Ok(bytes as u64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_parse_threshold_bytes() {
        assert_eq!(parse_threshold("500").unwrap(), 500);
        assert_eq!(parse_threshold("500b").unwrap(), 500);
        assert_eq!(parse_threshold("1KB").unwrap(), 1024);
    }

    #[test]
    fn test_parse_threshold_mb() {
        assert_eq!(parse_threshold("1MB").unwrap(), 1024 * 1024);
        assert_eq!(parse_threshold("2m").unwrap(), 2 * 1024 * 1024);
        assert_eq!(parse_threshold("1.5MB").unwrap(), (1.5 * 1024.0 * 1024.0) as u64);
    }

    #[test]
    fn test_parse_threshold_gb() {
        assert_eq!(parse_threshold("1GB").unwrap(), 1024 * 1024 * 1024);
        assert_eq!(parse_threshold("1g").unwrap(), 1024 * 1024 * 1024);
    }

    #[test]
    fn test_parse_threshold_invalid() {
        assert!(parse_threshold("").is_err());
    }

    #[test]
    fn test_scan_empty_directory() -> Result<()> {
        let tmp = TempDir::new()?;
        let entries = scan_directory(tmp.path(), usize::MAX)?;
        assert!(!entries.is_empty(), "Should have at least the '.' entry");
        Ok(())
    }

    #[test]
    fn test_scan_with_files() -> Result<()> {
        let tmp = TempDir::new()?;
        fs::write(tmp.path().join("file1.txt"), "hello")?;
        fs::write(tmp.path().join("file2.txt"), "world!")?;
        fs::create_dir(tmp.path().join("subdir"))?;
        fs::write(tmp.path().join("subdir/file3.txt"), "in subdir")?;

        let entries = scan_directory(tmp.path(), usize::MAX)?;
        let dot = entries.iter().find(|e| e.path == ".").unwrap();
        assert!(dot.size > 0, "Root should have non-zero size");
        assert!(dot.file_count >= 3, "Root should have file count >= 3");
        Ok(())
    }

    #[test]
    fn test_scan_depth_limit() -> Result<()> {
        let tmp = TempDir::new()?;
        fs::create_dir_all(tmp.path().join("a/b/c"))?;
        fs::write(tmp.path().join("a/b/c/file.txt"), "deep file")?;

        let entries_depth_0 = scan_directory(tmp.path(), 0)?;
        let dot = entries_depth_0.iter().find(|e| e.path == ".").unwrap();
        assert_eq!(dot.file_count, 0, "Depth 0 should not count files in subdirs");

        let entries_depth_1 = scan_directory(tmp.path(), 1)?;
        let dot = entries_depth_1.iter().find(|e| e.path == ".").unwrap();
        assert_eq!(dot.file_count, 0, "Depth 1 should only count top-level files");

        Ok(())
    }

    #[test]
    fn test_scan_nonexistent_path() {
        let result = scan_directory(Path::new("/nonexistent/path/xyz123"), usize::MAX);
        assert!(result.is_err());
    }

    #[test]
    fn test_package_manager_detection() {
        assert!(crate::types::is_package_manager_dir("node_modules"));
        assert!(crate::types::is_package_manager_dir("target"));
        assert!(crate::types::is_package_manager_dir(".venv"));
        assert!(crate::types::is_package_manager_dir("project/node_modules"));
        assert!(crate::types::is_package_manager_dir("some/path/.git"));
        assert!(!crate::types::is_package_manager_dir("src"));
        assert!(!crate::types::is_package_manager_dir("documents"));
    }

    #[test]
    fn test_compute_dir_size() -> Result<()> {
        let tmp = TempDir::new()?;
        fs::write(tmp.path().join("a.txt"), "aaaa")?;
        fs::write(tmp.path().join("b.txt"), "bbbb")?;

        let size = compute_dir_size(tmp.path())?;
        assert_eq!(size, 8, "Two 4-byte files = 8 bytes");
        Ok(())
    }
}
