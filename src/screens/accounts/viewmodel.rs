use ratatui::widgets::ListState;

use crate::models::Account;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    AccountList,   // Focus on left panel
    AccountDetail, // Focus on right panel
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchMode {
    Normal,
    Searching,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetailMode {
    ViewTransactions, // Viewing transaction list
    AddTransaction,   // In transaction wizard mode
    AddAccount,       // In account wizard mode
}

#[derive(Debug)]
pub struct AccountsViewModel {
    pub accounts: Vec<Account>,            // From global state
    pub filtered_accounts: Vec<Account>,   // Filtered by search
    pub search_query: String,              // Search input
    pub search_mode: SearchMode,           // Normal or searching
    pub account_list_state: ListState,     // Selection in left panel
    pub transaction_list_state: ListState, // Selection in right panel
    pub active_panel: Panel,               // Which panel has focus
    pub detail_mode: DetailMode,           // View or wizard mode

    // Transaction wizard state
    pub wizard_step: usize,        // 0=date, 1=amount
    pub wizard_date_input: String, // YYYY-MM-DD
    pub wizard_amount_input: String, // dollars.cents
    pub wizard_error: Option<String>, // Error message to display

    // Account wizard state
    pub account_wizard_step: usize,     // 0=name, 1=kind
    pub account_name_input: String,     // Account name
    pub account_kind_index: usize,      // 0=Billable, 1=Ledger
    pub account_error: Option<String>,  // Error message for account creation
}

impl Default for AccountsViewModel {
    fn default() -> Self {
        // IMPORTANT: Don't call get_accounts() here to avoid mutex deadlock
        // We'll populate accounts when rendering
        Self {
            accounts: Vec::new(),
            filtered_accounts: Vec::new(),
            search_query: String::new(),
            search_mode: SearchMode::Normal,
            account_list_state: ListState::default(),
            transaction_list_state: ListState::default(),
            active_panel: Panel::AccountList,
            detail_mode: DetailMode::ViewTransactions,
            wizard_step: 0,
            wizard_date_input: String::new(),
            wizard_amount_input: String::new(),
            wizard_error: None,
            account_wizard_step: 0,
            account_name_input: String::new(),
            account_kind_index: 0,
            account_error: None,
        }
    }
}

impl AccountsViewModel {
    /// Initialize accounts with provided data (avoids mutex deadlock)
    pub fn init_accounts(&mut self, accounts: Vec<Account>) {
        if self.accounts.is_empty() && !accounts.is_empty() {
            self.accounts = accounts.clone();
            self.filtered_accounts = accounts;
            self.account_list_state.select(Some(0));
            self.reset_transaction_selection();
        }
    }

    // Search mode
    pub fn enter_search_mode(&mut self) {
        self.search_mode = SearchMode::Searching;
        // Clear the previous search to start fresh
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

    fn refilter_accounts(&mut self) {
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

    /// Refresh accounts from provided data (used after mutations)
    pub fn update_accounts(&mut self, accounts: Vec<Account>) {
        let selected_idx = self.account_list_state.selected();
        self.accounts = accounts;

        // Restore selection if still valid
        if let Some(idx) = selected_idx {
            if idx < self.accounts.len() {
                self.account_list_state.select(Some(idx));
            } else if !self.accounts.is_empty() {
                self.account_list_state.select(Some(0));
            } else {
                self.account_list_state.select(None);
            }
        } else if !self.accounts.is_empty() {
            self.account_list_state.select(Some(0));
        }

        self.reset_transaction_selection();
    }

    // Navigation
    pub fn next_account(&mut self) {
        if self.filtered_accounts.is_empty() {
            return;
        }
        let i = self.account_list_state.selected().unwrap_or(0);
        let next = (i + 1) % self.filtered_accounts.len();
        self.account_list_state.select(Some(next));
        self.reset_transaction_selection();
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
        self.reset_transaction_selection();
    }

    pub fn next_transaction(&mut self) {
        if let Some(account) = self.selected_account() {
            let count = account.transaction_count();
            if count == 0 {
                return;
            }

            let i = self.transaction_list_state.selected().unwrap_or(0);
            let next = (i + 1) % count;
            self.transaction_list_state.select(Some(next));
        }
    }

    pub fn previous_transaction(&mut self) {
        if let Some(account) = self.selected_account() {
            let count = account.transaction_count();
            if count == 0 {
                return;
            }

            let i = self.transaction_list_state.selected().unwrap_or(0);
            let prev = if i == 0 { count - 1 } else { i - 1 };
            self.transaction_list_state.select(Some(prev));
        }
    }

    fn reset_transaction_selection(&mut self) {
        if let Some(account) = self.selected_account() {
            if account.transaction_count() > 0 {
                self.transaction_list_state.select(Some(0));
            } else {
                self.transaction_list_state.select(None);
            }
        }
    }

    // Panel management
    pub fn focus_left(&mut self) {
        self.active_panel = Panel::AccountList;
    }

    pub fn focus_right(&mut self) {
        self.active_panel = Panel::AccountDetail;
        if let Some(account) = self.selected_account() {
            if account.transaction_count() > 0
                && self.transaction_list_state.selected().is_none()
            {
                self.transaction_list_state.select(Some(0));
            }
        }
    }

    pub fn selected_account(&self) -> Option<&Account> {
        self.account_list_state
            .selected()
            .and_then(|i| self.filtered_accounts.get(i))
    }

    // Transaction wizard
    pub fn start_add_transaction(&mut self) {
        self.detail_mode = DetailMode::AddTransaction;
        self.wizard_step = 0;
        self.wizard_date_input.clear();
        self.wizard_amount_input.clear();
        self.wizard_error = None;
    }

    // Account wizard
    pub fn start_add_account(&mut self) {
        self.detail_mode = DetailMode::AddAccount;
        self.active_panel = Panel::AccountDetail;
        self.account_wizard_step = 0;
        self.account_name_input.clear();
        self.account_kind_index = 0;
        self.account_error = None;
    }

    pub fn cancel_add_account(&mut self) {
        self.detail_mode = DetailMode::ViewTransactions;
        self.active_panel = Panel::AccountList;
        self.account_wizard_step = 0;
        self.account_name_input.clear();
        self.account_kind_index = 0;
        self.account_error = None;
    }

    pub fn next_account_wizard_step(&mut self) {
        if self.account_wizard_step < 1 {
            self.account_wizard_step += 1;
        }
    }

    pub fn previous_account_wizard_step(&mut self) {
        if self.account_wizard_step > 0 {
            self.account_wizard_step -= 1;
        }
    }

    pub fn next_account_kind(&mut self) {
        self.account_kind_index = if self.account_kind_index == 0 { 1 } else { 0 };
        self.account_error = None;
    }

    pub fn previous_account_kind(&mut self) {
        self.account_kind_index = if self.account_kind_index == 0 { 1 } else { 0 };
        self.account_error = None;
    }

    pub fn push_account_name_char(&mut self, c: char) {
        self.account_name_input.push(c);
        self.account_error = None;
    }

    pub fn pop_account_name_char(&mut self) {
        self.account_name_input.pop();
        self.account_error = None;
    }

    pub fn submit_account(&mut self, app_data: &mut crate::context::AppData) -> Result<(), String> {
        use crate::models::AccountKind;

        let name = self.account_name_input.trim().to_string();
        if name.is_empty() {
            return Err("Account name cannot be empty".into());
        }

        // Check for duplicate names
        if self.accounts.iter().any(|a| a.name() == &name) {
            return Err("Account with this name already exists".into());
        }

        let kind = if self.account_kind_index == 0 {
            AccountKind::Billable
        } else {
            AccountKind::Ledger
        };

        let new_account = Account::new(name.clone(), kind);

        // Add to local state
        self.accounts.push(new_account.clone());
        self.accounts.sort_by(|a, b| a.name().cmp(b.name()));

        // Add to global state
        app_data.accounts.insert(new_account);

        // Record mutation
        use crate::history::{Mutation, MutationKind};
        app_data.history.add(Mutation::new(MutationKind::AccountAdded {
            name: name.clone(),
        }));

        // Refresh notifications
        app_data.refresh_notifications();

        // Refilter to update filtered_accounts
        self.refilter_accounts();

        // Select the new account in filtered list
        if let Some(idx) = self.filtered_accounts.iter().position(|a| a.name() == &name) {
            self.account_list_state.select(Some(idx));
        }

        self.cancel_add_account();
        Ok(())
    }

    pub fn cancel_add_transaction(&mut self) {
        self.detail_mode = DetailMode::ViewTransactions;
        self.wizard_step = 0;
        self.wizard_date_input.clear();
        self.wizard_amount_input.clear();
        self.wizard_error = None;
    }

    pub fn next_wizard_step(&mut self) {
        if self.wizard_step < 1 {
            self.wizard_step += 1;
        }
    }

    pub fn previous_wizard_step(&mut self) {
        if self.wizard_step > 0 {
            self.wizard_step -= 1;
        }
    }

    pub fn push_wizard_char(&mut self, c: char) {
        // Clear error when user starts typing
        self.wizard_error = None;

        match self.wizard_step {
            0 => self.wizard_date_input.push(c),
            1 => self.wizard_amount_input.push(c),
            _ => {}
        }
    }

    pub fn pop_wizard_char(&mut self) {
        // Clear error when user edits
        self.wizard_error = None;

        match self.wizard_step {
            0 => {
                self.wizard_date_input.pop();
            }
            1 => {
                self.wizard_amount_input.pop();
            }
            _ => {}
        }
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

        if let Some(account) = self.selected_account() {
            let account_name = account.name().to_string();

            // Update the account in local state
            if let Some(acc) = self.accounts.iter_mut().find(|a| a.name() == account_name) {
                acc.add_transaction(transaction);
            }

            // Update in global state (app_data is already inside with_state, no mutex call needed)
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

            self.cancel_add_transaction();
            Ok(())
        } else {
            Err("No account selected".into())
        }
    }


    pub fn delete_selected_account(&mut self, app_data: &mut crate::context::AppData) -> bool {
        if let Some(idx) = self.account_list_state.selected() {
            if let Some(account) = self.filtered_accounts.get(idx).cloned() {
                let account_name = account.name().to_string();

                // Remove from global state (app_data is already inside with_state, no mutex call needed)
                app_data.accounts.remove(&account);

                // Record mutation
                use crate::history::{Mutation, MutationKind};
                app_data.history.add(Mutation::new(MutationKind::AccountDeleted {
                    name: account_name,
                }));

                // Refresh notifications
                app_data.refresh_notifications();

                // Remove from local state - find and remove from main accounts list
                if let Some(main_idx) = self.accounts.iter().position(|a| a.name() == account.name()) {
                    self.accounts.remove(main_idx);
                }

                // Refilter to update filtered_accounts
                self.refilter_accounts();

                // Update selection
                if self.filtered_accounts.is_empty() {
                    self.account_list_state.select(None);
                } else if idx >= self.filtered_accounts.len() {
                    self.account_list_state.select(Some(self.filtered_accounts.len() - 1));
                }

                self.reset_transaction_selection();
                true
            } else {
                false
            }
        } else {
            false
        }
    }

    pub fn delete_selected_transaction(&mut self, app_data: &mut crate::context::AppData) -> bool {
        if let Some(txn_idx) = self.transaction_list_state.selected() {
            if let Some(account_idx) = self.account_list_state.selected() {
                // Get the account from filtered list
                if let Some(filtered_account) = self.filtered_accounts.get(account_idx) {
                    let account_name = filtered_account.name().to_string();
                    let transactions: Vec<_> = filtered_account.transactions().iter().cloned().collect();

                    if let Some(transaction_to_remove) = transactions.get(txn_idx) {
                        // Record mutation before removal
                        use crate::history::{Mutation, MutationKind};
                        app_data.history.add(Mutation::new(MutationKind::TransactionDeleted {
                            account: account_name.clone(),
                            amount: transaction_to_remove.amount().format(),
                            date: transaction_to_remove.date().to_string(),
                        }));

                        // Refresh notifications
                        app_data.refresh_notifications();

                        // Update in main accounts list
                        if let Some(account) = self.accounts.iter_mut().find(|a| a.name() == account_name) {
                            account.remove_transaction(transaction_to_remove);
                        }

                        // Update in global state
                        if let Some(global_acc) = app_data.accounts.iter().find(|a| a.name() == account_name).cloned() {
                            app_data.accounts.remove(&global_acc);
                            let mut updated_acc = global_acc;
                            updated_acc.remove_transaction(transaction_to_remove);
                            app_data.accounts.insert(updated_acc);
                        }

                        // Refilter to update filtered_accounts
                        self.refilter_accounts();

                        // Update transaction selection
                        if let Some(updated_account) = self.filtered_accounts.get(account_idx) {
                            let remaining_count = updated_account.transaction_count();
                            if remaining_count == 0 {
                                self.transaction_list_state.select(None);
                            } else if txn_idx >= remaining_count {
                                self.transaction_list_state.select(Some(remaining_count - 1));
                            }
                        }

                        return true;
                    }
                }
            }
        }
        false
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
