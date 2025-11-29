use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{BufReader, BufWriter};
use std::path::{Path, PathBuf};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

use crate::models::Account;

const STORE_DIR: &str = "./.store";
const BACKUPS_DIR: &str = "./.store/backups";
const DATA_FILE: &str = "./.store/data.json";
const MAX_BACKUPS: usize = 5;

/// Serializable subset of AppData (excludes session-only fields)
#[derive(Debug, Serialize, Deserialize)]
pub struct PersistedData {
    pub accounts: BTreeSet<Account>,
}

impl PersistedData {
    pub fn new(accounts: BTreeSet<Account>) -> Self {
        Self { accounts }
    }
}

/// Ensures storage directories exist
fn ensure_directories() -> Result<(), String> {
    fs::create_dir_all(STORE_DIR)
        .map_err(|e| format!("Failed to create store directory: {}", e))?;
    fs::create_dir_all(BACKUPS_DIR)
        .map_err(|e| format!("Failed to create backups directory: {}", e))?;
    Ok(())
}

/// Load data from JSON file
pub fn load_data() -> Result<PersistedData, String> {
    let path = Path::new(DATA_FILE);

    if !path.exists() {
        // First run - no data file exists yet
        return Ok(PersistedData {
            accounts: BTreeSet::new(),
        });
    }

    let file = File::open(path)
        .map_err(|e| format!("Failed to open data file: {}", e))?;

    let reader = BufReader::new(file);

    serde_json::from_reader(reader)
        .map_err(|e| format!("Failed to parse data file (corrupted JSON): {}", e))
}

/// Save data to JSON file
pub fn save_data(data: &PersistedData) -> Result<(), String> {
    ensure_directories()?;

    let path = Path::new(DATA_FILE);
    let file = File::create(path)
        .map_err(|e| format!("Failed to create data file: {}", e))?;

    let writer = BufWriter::new(file);

    serde_json::to_writer_pretty(writer, data)
        .map_err(|e| format!("Failed to write data file: {}", e))?;

    Ok(())
}

/// Create a timestamped backup file
pub fn create_backup(data: &PersistedData) -> Result<(), String> {
    ensure_directories()?;

    // Generate timestamp filename
    let now = OffsetDateTime::now_utc();
    let timestamp = format!(
        "{:04}-{:02}-{:02}_{:02}{:02}{:02}",
        now.year(),
        u8::from(now.month()),
        now.day(),
        now.hour(),
        now.minute(),
        now.second()
    );

    let backup_filename = format!("{}/backup_{}.json", BACKUPS_DIR, timestamp);
    let backup_path = Path::new(&backup_filename);

    let file = File::create(backup_path)
        .map_err(|e| format!("Failed to create backup file: {}", e))?;

    let writer = BufWriter::new(file);

    serde_json::to_writer_pretty(writer, data)
        .map_err(|e| format!("Failed to write backup file: {}", e))?;

    // Cleanup old backups
    cleanup_old_backups()?;

    Ok(())
}

/// Remove old backups, keeping only the MAX_BACKUPS most recent
fn cleanup_old_backups() -> Result<(), String> {
    let backups_path = Path::new(BACKUPS_DIR);

    let mut backups: Vec<PathBuf> = fs::read_dir(backups_path)
        .map_err(|e| format!("Failed to read backups directory: {}", e))?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| {
            path.is_file()
            && path.extension().and_then(|s| s.to_str()) == Some("json")
            && path.file_name()
                .and_then(|s| s.to_str())
                .map(|s| s.starts_with("backup_"))
                .unwrap_or(false)
        })
        .collect();

    if backups.len() <= MAX_BACKUPS {
        return Ok(());
    }

    // Sort by filename (timestamp is in filename, so lexicographic sort works)
    backups.sort();

    // Keep the most recent MAX_BACKUPS files
    let to_delete = backups.len() - MAX_BACKUPS;

    for path in backups.iter().take(to_delete) {
        fs::remove_file(path)
            .map_err(|e| format!("Failed to delete old backup {:?}: {}", path, e))?;
    }

    Ok(())
}
