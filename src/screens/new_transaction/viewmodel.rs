use ratatui::widgets::ListState;
use crate::models::Account;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchMode {
    Normal,
    Searching,
}

#[derive(Debug)]
pub struct NewTransactionViewModel {
    pub accounts: Vec<Account>,
    pub filtered_accounts: Vec<Account>,
    pub search_query: String,
    pub search_mode: SearchMode,
    pub account_list_state: ListState,

    // Wizard state
    pub wizard_step: usize,           // 0=account, 1=date, 2=amount
    pub selected_account_name: Option<String>,
    pub wizard_date_input: String,    // YYYY-MM-DD
    pub wizard_amount_input: String,  // dollars.cents
    pub wizard_error: Option<String>, // Error message to display
}

impl Default for NewTransactionViewModel {
    fn default() -> Self {
        Self {
            accounts: Vec::new(),
            filtered_accounts: Vec::new(),
            search_query: String::new(),
            search_mode: SearchMode::Normal,
            account_list_state: ListState::default(),
            wizard_step: 0,
            selected_account_name: None,
            wizard_date_input: String::new(),
            wizard_amount_input: String::new(),
            wizard_error: None,
        }
    }
}

impl NewTransactionViewModel {
    /// Initialize accounts with provided data (avoids mutex deadlock)
    pub fn init_accounts(&mut self, accounts: Vec<Account>) {
        if self.accounts.is_empty() && !accounts.is_empty() {
            self.accounts = accounts.clone();
            self.filtered_accounts = accounts;
            self.account_list_state.select(Some(0));
        }
    }

    // Search mode
    pub fn enter_search_mode(&mut self) {
        self.search_mode = SearchMode::Searching;
        self.search_query.clear();
        self.refilter_accounts();
    }

    pub fn clear_search(&mut self) {
        self.search_query.clear();
        self.refilter_accounts();
    }

    pub fn exit_search_mode(&mut self) {
        self.search_mode = SearchMode::Normal;
        // Don't clear search query or refilter - keep the filtered results
    }

    pub fn push_search_char(&mut self, c: char) {
        self.search_query.push(c);
        self.refilter_accounts();
    }

    pub fn pop_search_char(&mut self) {
        self.search_query.pop();
        self.refilter_accounts();
    }

    pub fn refilter_accounts(&mut self) {
        if self.search_query.is_empty() {
            self.filtered_accounts = self.accounts.clone();
        } else {
            self.filtered_accounts = self
                .accounts
                .iter()
                .filter(|acct| fuzzy_match(&self.search_query, acct.name()))
                .cloned()
                .collect();
        }

        if self.filtered_accounts.is_empty() {
            self.account_list_state.select(None);
        } else {
            let idx = self
                .account_list_state
                .selected()
                .unwrap_or(0)
                .min(self.filtered_accounts.len() - 1);
            self.account_list_state.select(Some(idx));
        }
    }

    pub fn get_display_accounts(&self) -> &[Account] {
        &self.filtered_accounts
    }

    // Navigation
    pub fn next_account(&mut self) {
        if self.filtered_accounts.is_empty() {
            return;
        }
        let i = self.account_list_state.selected().unwrap_or(0);
        let next = (i + 1) % self.filtered_accounts.len();
        self.account_list_state.select(Some(next));
    }

    pub fn previous_account(&mut self) {
        if self.filtered_accounts.is_empty() {
            return;
        }
        let i = self.account_list_state.selected().unwrap_or(0);
        let prev = if i == 0 {
            self.filtered_accounts.len() - 1
        } else {
            i - 1
        };
        self.account_list_state.select(Some(prev));
    }

    pub fn selected_account(&self) -> Option<&Account> {
        self.account_list_state
            .selected()
            .and_then(|i| self.filtered_accounts.get(i))
    }

    // Wizard navigation
    pub fn select_account_and_continue(&mut self) {
        if let Some(account) = self.selected_account() {
            self.selected_account_name = Some(account.name().to_string());
            self.wizard_step = 1; // Move to date input
            self.wizard_error = None;
        }
    }

    pub fn next_wizard_step(&mut self) {
        if self.wizard_step < 2 {
            self.wizard_step += 1;
        }
    }

    pub fn previous_wizard_step(&mut self) {
        if self.wizard_step > 0 {
            self.wizard_step -= 1;
            self.wizard_error = None;
        }
    }

    pub fn push_wizard_char(&mut self, c: char) {
        // Clear error when user starts typing
        self.wizard_error = None;

        match self.wizard_step {
            1 => self.wizard_date_input.push(c),
            2 => self.wizard_amount_input.push(c),
            _ => {}
        }
    }

    pub fn pop_wizard_char(&mut self) {
        // Clear error when user edits
        self.wizard_error = None;

        match self.wizard_step {
            1 => {
                self.wizard_date_input.pop();
            }
            2 => {
                self.wizard_amount_input.pop();
            }
            _ => {}
        }
    }

    pub fn cancel_wizard(&mut self) {
        self.wizard_step = 0;
        self.selected_account_name = None;
        self.wizard_date_input.clear();
        self.wizard_amount_input.clear();
        self.wizard_error = None;
        self.search_query.clear();
        self.search_mode = SearchMode::Normal;
        self.refilter_accounts();
    }

    pub fn submit_transaction(&mut self, app_data: &mut crate::context::AppData) -> Result<(), String> {
        use crate::models::{Money, Transaction};
        use time::macros::format_description;

        // Parse date (format: YYYY-MM-DD)
        let format = format_description!("[year]-[month]-[day]");
        let date = time::Date::parse(&self.wizard_date_input, &format)
            .map_err(|_| "Invalid date format. Use YYYY-MM-DD")?;

        // Parse amount (format: dollars.cents or just dollars)
        let amount_cents: i64 = if self.wizard_amount_input.contains('.') {
            let parts: Vec<&str> = self.wizard_amount_input.split('.').collect();
            if parts.len() != 2 {
                return Err("Invalid amount format. Use XX.XX".into());
            }
            let dollars: i64 = parts[0]
                .parse()
                .map_err(|_| "Invalid dollar amount")?;
            if dollars < 0 {
                return Err("Amount must be positive".into());
            }
            let cents_str = parts[1];
            if cents_str.len() > 2 {
                return Err("Too many decimal places".into());
            }
            let cents: i64 = cents_str.parse().map_err(|_| "Invalid cent amount")?;
            dollars * 100 + cents
        } else {
            let dollars: i64 = self
                .wizard_amount_input
                .parse()
                .map_err(|_| "Invalid amount")?;
            if dollars < 0 {
                return Err("Amount must be positive".into());
            }
            dollars * 100
        };

        let transaction = Transaction::new(date, Money::new(amount_cents));

        if let Some(account_name) = &self.selected_account_name {
            // Update the account in local state
            if let Some(acc) = self.accounts.iter_mut().find(|a| a.name() == account_name) {
                acc.add_transaction(transaction);
            }

            // Update in global state
            if let Some(acc) = app_data.accounts.iter().find(|a| a.name() == account_name).cloned() {
                app_data.accounts.remove(&acc);
                let mut updated_acc = acc;
                updated_acc.add_transaction(transaction);
                app_data.accounts.insert(updated_acc);
            }

            // Record mutation
            use crate::history::{Mutation, MutationKind};
            app_data.history.add(Mutation::new(MutationKind::TransactionAdded {
                account: account_name.clone(),
                amount: transaction.amount().format(),
                date: transaction.date().to_string(),
            }));

            // Refresh notifications
            app_data.refresh_notifications();

            // Refilter to update filtered_accounts
            self.refilter_accounts();

            // Reset wizard and go back to home
            self.cancel_wizard();
            crate::context::set_screen(crate::screens::Screen::Home(Default::default()));
            Ok(())
        } else {
            Err("No account selected".into())
        }
    }
}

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
