use ratatui::widgets::{TableState, ListState};
use crate::models::{Account, Money, Transaction};
use std::collections::HashMap;
use time::{Month, OffsetDateTime};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Normal,      // Navigate table
    Visual,      // View account transaction details
    YearInput,   // Type year to change view
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VisualPanel {
    Table,           // Focus on account table
    TransactionList, // Focus on transaction list
}

#[derive(Debug, Clone)]
pub struct AccountRow {
    pub account_name: String,
    pub monthly_totals: [Option<Money>; 12],  // Jan-Dec, None = no data
}

#[derive(Debug)]
pub struct AnnualReportViewModel {
    // Data
    pub accounts: Vec<Account>,
    pub year: i32,
    pub account_rows: Vec<AccountRow>,
    pub total_row: [Option<Money>; 12],

    // UI State
    pub mode: Mode,
    pub table_state: TableState,
    pub transaction_list_state: ListState,
    pub visual_panel: VisualPanel,

    // Year Input
    pub year_input: String,
    pub year_input_error: Option<String>,
}

impl Default for AnnualReportViewModel {
    fn default() -> Self {
        let current_year = OffsetDateTime::now_utc().year();

        Self {
            accounts: Vec::new(),
            year: current_year,
            account_rows: Vec::new(),
            total_row: [None; 12],
            mode: Mode::Normal,
            table_state: TableState::default(),
            transaction_list_state: ListState::default(),
            visual_panel: VisualPanel::Table,
            year_input: String::new(),
            year_input_error: None,
        }
    }
}

impl AnnualReportViewModel {
    // Initialization methods

    pub fn init_accounts(&mut self, accounts: Vec<Account>) {
        // Only initialize if empty to avoid resetting state on re-renders
        if self.accounts.is_empty() {
            self.accounts = accounts;
            self.compute_monthly_totals();

            // Select first account if any
            if !self.account_rows.is_empty() {
                self.table_state.select(Some(0));
            }
        }
    }

    pub fn compute_monthly_totals(&mut self) {
        self.account_rows.clear();
        self.total_row = [None; 12];

        for account in &self.accounts {
            let mut monthly_sums: HashMap<Month, Money> = HashMap::new();

            // Filter transactions for this year and sum by month
            for transaction in account.transactions() {
                if transaction.date().year() == self.year {
                    let month = transaction.date().month();
                    let entry = monthly_sums.entry(month).or_insert_with(|| Money::new(0));
                    *entry = entry.add(transaction.amount());
                }
            }

            // Convert HashMap to fixed array
            let mut monthly_totals = [None; 12];
            for (month, money) in monthly_sums {
                let idx = month_to_index(month);
                monthly_totals[idx] = Some(money);

                // Add to total row
                if let Some(existing_total) = self.total_row[idx] {
                    self.total_row[idx] = Some(existing_total.add(&money));
                } else {
                    self.total_row[idx] = Some(money);
                }
            }

            self.account_rows.push(AccountRow {
                account_name: account.name().to_string(),
                monthly_totals,
            });
        }
    }

    pub fn change_year(&mut self, new_year: i32) {
        self.year = new_year;
        self.compute_monthly_totals();
    }

    // Navigation methods

    pub fn next_account(&mut self) {
        let count = self.account_rows.len();
        if count == 0 {
            return;
        }
        let i = self.table_state.selected().unwrap_or(0);
        self.table_state.select(Some((i + 1) % count));
    }

    pub fn previous_account(&mut self) {
        let count = self.account_rows.len();
        if count == 0 {
            return;
        }
        let i = self.table_state.selected().unwrap_or(0);
        let prev = if i == 0 { count - 1 } else { i - 1 };
        self.table_state.select(Some(prev));
    }

    pub fn focus_table(&mut self) {
        self.visual_panel = VisualPanel::Table;
    }

    pub fn focus_transaction_list(&mut self) {
        self.visual_panel = VisualPanel::TransactionList;
    }

    pub fn next_transaction(&mut self) {
        let count = self.get_selected_account_transactions().len();
        if count == 0 {
            return;
        }
        let i = self.transaction_list_state.selected().unwrap_or(0);
        self.transaction_list_state.select(Some((i + 1) % count));
    }

    pub fn previous_transaction(&mut self) {
        let count = self.get_selected_account_transactions().len();
        if count == 0 {
            return;
        }
        let i = self.transaction_list_state.selected().unwrap_or(0);
        let prev = if i == 0 { count - 1 } else { i - 1 };
        self.transaction_list_state.select(Some(prev));
    }

    // Mode management methods

    pub fn enter_visual_mode(&mut self) {
        if self.table_state.selected().is_some() {
            self.mode = Mode::Visual;
            self.visual_panel = VisualPanel::Table;
            // Reset transaction selection
            let transactions = self.get_selected_account_transactions();
            if !transactions.is_empty() {
                self.transaction_list_state.select(Some(0));
            }
        }
    }

    pub fn exit_visual_mode(&mut self) {
        self.mode = Mode::Normal;
    }

    pub fn enter_year_input_mode(&mut self) {
        self.mode = Mode::YearInput;
        self.year_input.clear();
        self.year_input_error = None;
    }

    pub fn exit_year_input_mode(&mut self) {
        self.mode = Mode::Normal;
        self.year_input.clear();
        self.year_input_error = None;
    }

    // Year input methods

    pub fn push_year_char(&mut self, c: char) {
        if self.year_input.len() < 4 && c.is_ascii_digit() {
            self.year_input.push(c);
            self.year_input_error = None;
        }
    }

    pub fn pop_year_char(&mut self) {
        self.year_input.pop();
        self.year_input_error = None;
    }

    pub fn submit_year(&mut self) {
        if self.year_input.len() != 4 {
            self.year_input_error = Some("Year must be 4 digits".to_string());
            return;
        }

        match self.year_input.parse::<i32>() {
            Ok(new_year) if (1900..=2100).contains(&new_year) => {
                self.change_year(new_year);
                self.exit_year_input_mode();
            }
            Ok(_) => {
                self.year_input_error = Some("Year must be between 1900-2100".to_string());
            }
            Err(_) => {
                self.year_input_error = Some("Invalid year".to_string());
            }
        }
    }

    // Helper methods

    pub fn get_selected_account(&self) -> Option<&Account> {
        self.table_state
            .selected()
            .and_then(|idx| self.accounts.get(idx))
    }

    pub fn get_selected_account_transactions(&self) -> Vec<Transaction> {
        if let Some(account) = self.get_selected_account() {
            let mut transactions: Vec<Transaction> = account
                .transactions()
                .iter()
                .filter(|txn| txn.date().year() == self.year)
                .cloned()
                .collect();
            transactions.sort_by_key(|txn| txn.date());
            transactions
        } else {
            Vec::new()
        }
    }
}

// Helper function to convert Month enum to array index
fn month_to_index(month: Month) -> usize {
    match month {
        Month::January => 0,
        Month::February => 1,
        Month::March => 2,
        Month::April => 3,
        Month::May => 4,
        Month::June => 5,
        Month::July => 6,
        Month::August => 7,
        Month::September => 8,
        Month::October => 9,
        Month::November => 10,
        Month::December => 11,
    }
}
