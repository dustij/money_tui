use ratatui::widgets::ListState;
use std::path::PathBuf;

use super::file_discovery::{self, CsvFile};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchMode {
    Normal,      // Manual path entry
    Searching,   // Fuzzy file search
}

#[derive(Debug)]
pub struct ImportViewModel {
    // Existing fields
    pub file_path_input: String,
    pub import_result: Option<Result<Vec<String>, String>>,
    pub is_importing: bool,

    // New file discovery fields
    pub search_mode: SearchMode,
    pub discovered_files: Vec<CsvFile>,
    pub filtered_files: Vec<CsvFile>,
    pub search_query: String,
    pub file_list_state: ListState,
    pub scan_directory: PathBuf,
    pub scan_error: Option<String>,
}

impl Default for ImportViewModel {
    fn default() -> Self {
        let mut vm = Self {
            file_path_input: String::new(),
            import_result: None,
            is_importing: false,
            search_mode: SearchMode::Normal,
            discovered_files: Vec::new(),
            filtered_files: Vec::new(),
            search_query: String::new(),
            file_list_state: ListState::default(),
            scan_directory: PathBuf::new(),
            scan_error: None,
        };

        vm.init_file_discovery();
        vm
    }
}

impl ImportViewModel {
    pub fn push_char(&mut self, c: char) {
        self.file_path_input.push(c);
        self.import_result = None; // Clear previous result
    }

    pub fn pop_char(&mut self) {
        self.file_path_input.pop();
        self.import_result = None; // Clear previous result
    }

    pub fn clear_input(&mut self) {
        self.file_path_input.clear();
        self.import_result = None;
        self.is_importing = false;
    }

    pub fn attempt_import(&mut self, app_data: &mut crate::context::AppData) {
        self.is_importing = true;

        if self.file_path_input.trim().is_empty() {
            self.import_result = Some(Err("File path cannot be empty".to_string()));
            self.is_importing = false;
            return;
        }

        let result = app_data.import_from_csv(self.file_path_input.trim());
        self.import_result = Some(result);
        self.is_importing = false;
    }

    // File discovery methods

    pub fn init_file_discovery(&mut self) {
        self.scan_directory = file_discovery::get_scan_directory();

        match file_discovery::scan_for_csv_files(&self.scan_directory) {
            Ok(files) => {
                self.discovered_files = files;
                self.filtered_files = self.discovered_files.clone();
                self.scan_error = None;

                // Select first file if any found
                if !self.filtered_files.is_empty() {
                    self.file_list_state.select(Some(0));
                }
            }
            Err(e) => {
                self.scan_error = Some(e);
                self.discovered_files.clear();
                self.filtered_files.clear();
            }
        }
    }

    pub fn enter_search_mode(&mut self) {
        self.search_mode = SearchMode::Searching;
        self.search_query.clear();
        self.refilter_files();
    }

    pub fn exit_search_mode(&mut self) {
        self.search_mode = SearchMode::Normal;
        self.search_query.clear();
        self.refilter_files();
    }

    pub fn clear_search(&mut self) {
        self.search_query.clear();
        self.refilter_files();
    }

    pub fn push_search_char(&mut self, c: char) {
        self.search_query.push(c);
        self.refilter_files();
    }

    pub fn pop_search_char(&mut self) {
        self.search_query.pop();
        self.refilter_files();
    }

    pub fn refilter_files(&mut self) {
        if self.search_query.is_empty() {
            self.filtered_files = self.discovered_files.clone();
        } else {
            self.filtered_files = self
                .discovered_files
                .iter()
                .filter(|file| fuzzy_match(&self.search_query, &file.relative_path))
                .cloned()
                .collect();
        }

        // Update selection
        if self.filtered_files.is_empty() {
            self.file_list_state.select(None);
        } else {
            self.file_list_state.select(Some(0));
        }
    }

    pub fn next_file(&mut self) {
        if self.filtered_files.is_empty() {
            return;
        }

        let current = self.file_list_state.selected().unwrap_or(0);
        let next = (current + 1) % self.filtered_files.len();
        self.file_list_state.select(Some(next));
    }

    pub fn previous_file(&mut self) {
        if self.filtered_files.is_empty() {
            return;
        }

        let current = self.file_list_state.selected().unwrap_or(0);
        let previous = if current == 0 {
            self.filtered_files.len() - 1
        } else {
            current - 1
        };
        self.file_list_state.select(Some(previous));
    }

    pub fn selected_file(&self) -> Option<&CsvFile> {
        self.file_list_state
            .selected()
            .and_then(|i| self.filtered_files.get(i))
    }

    pub fn select_current_file(&mut self) {
        if let Some(file) = self.selected_file() {
            self.file_path_input = file.full_path.to_string_lossy().to_string();
            self.exit_search_mode();
            self.import_result = None;
        }
    }

    pub fn rescan_files(&mut self) {
        self.init_file_discovery();
        self.refilter_files();
    }
}

/// Fuzzy match using subsequence matching algorithm
fn fuzzy_match(query: &str, candidate: &str) -> bool {
    let needle = query.to_lowercase();
    let mut q_chars = needle.chars();
    let mut current = q_chars.next();

    if current.is_none() {
        return true;
    }

    for c in candidate.to_lowercase().chars() {
        if Some(c) == current {
            current = q_chars.next();
            if current.is_none() {
                return true;
            }
        }
    }

    false
}
