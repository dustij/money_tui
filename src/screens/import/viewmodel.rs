#[derive(Debug)]
pub struct ImportViewModel {
    pub file_path_input: String,
    pub import_result: Option<Result<Vec<String>, String>>,
    pub is_importing: bool,
}

impl Default for ImportViewModel {
    fn default() -> Self {
        Self {
            file_path_input: String::new(),
            import_result: None,
            is_importing: false,
        }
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
}
