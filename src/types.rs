/// Data types for the `weigh` disk usage analyzer.
use serde::Serialize;
use std::path::PathBuf;

/// Known package manager / developer directories that weigh can flag.
pub const PACKAGE_MANAGER_DIRS: &[&str] = &[
    "node_modules",
    ".venv",
    "venv",
    "target",
    "vendor",
    ".git",
    "build",
    "dist",
    ".next",
    "__pycache__",
    ".cargo",
    ".swiftpm",
    ".gradle",
    ".m2",
    "bower_components",
    ".dart_tool",
    ".pub-cache",
    "Pods",
    ".build",
    ".stack-work",
    "elm-stuff",
    "bin",
    "obj",
];

/// Represents a scanned directory entry with its computed size.
#[derive(Debug, Clone, Serialize)]
pub struct DirEntry {
    /// Path relative to the scan root.
    pub path: String,
    /// Full absolute path.
    #[serde(skip_serializing)]
    #[allow(dead_code)]
    pub full_path: PathBuf,
    /// Total size in bytes of this entry.
    pub size: u64,
    /// Human-readable size string (e.g., "1.23 GB").
    #[serde(skip_serializing)]
    pub human_size: String,
    /// Number of files inside this entry.
    pub file_count: u64,
    /// Percentage of total scanned size (computed at construction using grand_total).
    #[serde(skip_serializing)]
    pub percentage: f64,
    /// Grand total size of all scanned items (recursive), used for correct percentages & header.
    #[serde(skip_serializing)]
    pub grand_total: u64,
    /// Whether this is a known package-manager directory.
    pub is_package_manager_dir: bool,
    /// Recursion depth from root.
    #[serde(skip_serializing)]
    #[allow(dead_code)]
    pub depth: usize,
}

impl DirEntry {
    /// Create a new DirEntry.
    pub fn new(
        path: String,
        full_path: PathBuf,
        size: u64,
        file_count: u64,
        total_size: u64,
        depth: usize,
    ) -> Self {
        let is_pkg = is_package_manager_dir(&path);
        let human_size = if size == 0 {
            "0 B".to_string()
        } else {
            humansize::format_size(size, humansize::BINARY)
        };
        let percentage = if total_size > 0 {
            (size as f64 / total_size as f64) * 100.0
        } else {
            0.0
        };

        DirEntry {
            path,
            full_path,
            size,
            human_size,
            file_count,
            percentage,
            grand_total: total_size,
            is_package_manager_dir: is_pkg,
            depth,
        }
    }
}

/// Determine if a given path string corresponds to a known package-manager directory.
pub(crate) fn is_package_manager_dir(path: &str) -> bool {
    let lower = path.to_lowercase();
    PACKAGE_MANAGER_DIRS
        .iter()
        .any(|&pkg_dir| {
            // Check if any path component matches a known dir
            lower == pkg_dir.to_lowercase()
                || lower.ends_with(&format!("/{}", pkg_dir.to_lowercase()))
                || lower.contains(&format!("/{}/", pkg_dir.to_lowercase()))
        })
}

/// Sort order for entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortBy {
    Name,
    Size,
    Count,
}

impl std::str::FromStr for SortBy {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "name" => Ok(SortBy::Name),
            "size" => Ok(SortBy::Size),
            "count" => Ok(SortBy::Count),
            _ => Err(format!(
                "Invalid sort option '{}'. Use 'name', 'size', or 'count'.",
                s
            )),
        }
    }
}

/// CLI arguments parsed by clap.
#[derive(Debug, clap::Parser)]
#[command(
    name = "weigh",
    version,
    about = "A developer-friendly disk usage analyzer",
    long_about = "weigh scans directories and shows what's eating disk space.\n\n\
It is developer-aware, detecting common package manager directories\n\
(node_modules, .venv, target, vendor, .git, build/, dist/, etc.)\n\
and can highlight or prioritize them.\n\n\
Examples:\n  weigh                          Scan current directory\n  weigh /path/to/dir             Scan specific directory\n  weigh --depth 2                Limit to 2 levels deep\n  weigh --json                   Output as JSON\n  weigh --threshold 100MB        Show only entries > 100 MB\n  weigh --sort name              Sort alphabetically\n  weigh --no-color               Disable colored output\n  weigh --sort count             Sort by file count"
)]
pub struct Args {
    /// Directory to scan (defaults to current directory).
    #[arg(default_value = ".")]
    pub path: String,

    /// Maximum recursion depth (0 = current dir only).
    #[arg(long, default_value_t = usize::MAX, value_parser = clap::value_parser!(usize))]
    pub depth: usize,

    /// Output as JSON.
    #[arg(long)]
    pub json: bool,

    /// Only show entries above this size (e.g., "10MB", "1.5GB", "500KB").
    #[arg(long)]
    pub threshold: Option<String>,

    /// Sort entries by field: name, size (default), or count.
    #[arg(long, default_value = "size")]
    pub sort: SortBy,

    /// Disable colored output.
    #[arg(long)]
    pub no_color: bool,

    /// Show package-manager directories first.
    #[arg(long)]
    pub dev_mode: bool,
}
