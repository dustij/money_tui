use crate::models::Account;

#[derive(Debug)]
pub struct ExportViewModel {
    pub accounts: Vec<Account>,
    pub file_path: String,
    pub status: ExportStatus,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExportStatus {
    Ready,
    Exporting,
    Success(String),
    Error(String),
}

impl Default for ExportViewModel {
    fn default() -> Self {
        Self {
            accounts: Vec::new(),
            file_path: String::new(),
            status: ExportStatus::Ready,
        }
    }
}

impl ExportViewModel {
    pub fn init_accounts(&mut self, accounts: Vec<Account>) {
        if self.accounts.is_empty() {
            self.accounts = accounts;
        }
    }

    pub fn push_char(&mut self, c: char) {
        self.file_path.push(c);
        self.status = ExportStatus::Ready;
    }

    pub fn pop_char(&mut self) {
        self.file_path.pop();
        self.status = ExportStatus::Ready;
    }

    pub fn export_to_csv(&mut self) {
        if self.file_path.is_empty() {
            self.status = ExportStatus::Error("File path cannot be empty".to_string());
            return;
        }

        self.status = ExportStatus::Exporting;

        match self.perform_export() {
            Ok(_) => {
                self.status = ExportStatus::Success(format!("Exported to {}", self.file_path));
            }
            Err(e) => {
                self.status = ExportStatus::Error(format!("Export failed: {}", e));
            }
        }
    }

    fn perform_export(&self) -> Result<(), String> {
        use std::fs::File;
        use std::io::Write;

        let mut file = File::create(&self.file_path)
            .map_err(|e| format!("Failed to create file: {}", e))?;

        // Write CSV header
        writeln!(file, "Account,Date,Amount")
            .map_err(|e| format!("Failed to write header: {}", e))?;

        // Write all transactions from all accounts
        for account in &self.accounts {
            for transaction in account.transactions() {
                writeln!(
                    file,
                    "{},{},{}",
                    account.name(),
                    transaction.date(),
                    transaction.amount().cents()
                )
                .map_err(|e| format!("Failed to write transaction: {}", e))?;
            }
        }

        Ok(())
    }
}
