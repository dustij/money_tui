use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct CsvFile {
    pub full_path: PathBuf,
    pub relative_path: String,
    pub display_name: String,
}

impl CsvFile {
    pub fn new(full_path: PathBuf, base_dir: &Path) -> Self {
        let relative_path = full_path
            .strip_prefix(base_dir)
            .unwrap_or(&full_path)
            .to_string_lossy()
            .to_string();

        let display_name = relative_path.clone();

        Self {
            full_path,
            relative_path,
            display_name,
        }
    }
}

/// Get the directory to scan for CSV files
pub fn get_scan_directory() -> PathBuf {
    // Use current directory or fallback to "." if unavailable
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

/// Scan directory tree for CSV files
pub fn scan_for_csv_files(scan_dir: &Path) -> Result<Vec<CsvFile>, String> {
    let mut results = Vec::new();

    if !scan_dir.exists() {
        return Err(format!("Directory does not exist: {}", scan_dir.display()));
    }

    if !scan_dir.is_dir() {
        return Err(format!("Path is not a directory: {}", scan_dir.display()));
    }

    scan_directory_recursive(scan_dir, scan_dir, &mut results)?;

    // Sort by relative path for consistent ordering
    results.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));

    Ok(results)
}

/// Recursively scan directory tree
fn scan_directory_recursive(
    base_dir: &Path,
    current_dir: &Path,
    results: &mut Vec<CsvFile>,
) -> Result<(), String> {
    let entries = match fs::read_dir(current_dir) {
        Ok(entries) => entries,
        Err(e) => {
            // Log warning to stderr and continue
            eprintln!("Warning: Failed to read directory {}: {}", current_dir.display(), e);
            return Ok(());
        }
    };

    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(e) => {
                eprintln!("Warning: Failed to read directory entry: {}", e);
                continue;
            }
        };

        let path = entry.path();

        // Get filename to check for hidden files
        let file_name = match path.file_name() {
            Some(name) => name.to_string_lossy(),
            None => continue,
        };

        // Skip hidden files (starting with '.')
        if file_name.starts_with('.') {
            continue;
        }

        let file_type = match entry.file_type() {
            Ok(ft) => ft,
            Err(e) => {
                eprintln!("Warning: Failed to get file type for {}: {}", path.display(), e);
                continue;
            }
        };

        if file_type.is_dir() {
            // Recursively scan subdirectory
            if let Err(e) = scan_directory_recursive(base_dir, &path, results) {
                eprintln!("Warning: Failed to scan directory {}: {}", path.display(), e);
            }
        } else if file_type.is_file() {
            // Check if file has .csv extension
            if let Some(ext) = path.extension() {
                if ext.eq_ignore_ascii_case("csv") {
                    results.push(CsvFile::new(path, base_dir));
                }
            }
        }
    }

    Ok(())
}

