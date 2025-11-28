use ratatui::widgets::ListState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    ViewNotifications,
    AddTransaction,
}

#[derive(Debug)]
pub struct NotificationsViewModel {
    pub account_list_state: ListState,
    pub view_mode: ViewMode,

    // Transaction wizard state
    pub wizard_step: usize,           // 0=date, 1=amount
    pub selected_account_name: Option<String>,
    pub selected_notification_index: Option<usize>,
    pub wizard_date_input: String,
    pub wizard_amount_input: String,
    pub wizard_error: Option<String>,
}

impl Default for NotificationsViewModel {
    fn default() -> Self {
        let mut state = ListState::default();
        state.select(Some(0));

        Self {
            account_list_state: state,
            view_mode: ViewMode::ViewNotifications,
            wizard_step: 0,
            selected_account_name: None,
            selected_notification_index: None,
            wizard_date_input: String::new(),
            wizard_amount_input: String::new(),
            wizard_error: None,
        }
    }
}

impl NotificationsViewModel {
    pub fn next_account(&mut self, max: usize) {
        if max == 0 {
            return;
        }
        let i = self.account_list_state.selected().unwrap_or(0);
        let next = (i + 1) % max;
        self.account_list_state.select(Some(next));
    }

    pub fn previous_account(&mut self, max: usize) {
        if max == 0 {
            return;
        }
        let i = self.account_list_state.selected().unwrap_or(0);
        let prev = if i == 0 { max - 1 } else { i - 1 };
        self.account_list_state.select(Some(prev));
    }

    pub fn start_add_transaction(&mut self, account_name: String, notification_index: usize) {
        self.view_mode = ViewMode::AddTransaction;
        self.selected_account_name = Some(account_name);
        self.selected_notification_index = Some(notification_index);
        self.wizard_step = 0;
        self.wizard_date_input.clear();
        self.wizard_amount_input.clear();
        self.wizard_error = None;
    }

    pub fn cancel_add_transaction(&mut self) {
        self.view_mode = ViewMode::ViewNotifications;
        self.wizard_step = 0;
        self.selected_account_name = None;
        self.selected_notification_index = None;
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
            self.wizard_error = None;
        }
    }

    pub fn push_wizard_char(&mut self, c: char) {
        self.wizard_error = None;
        match self.wizard_step {
            0 => self.wizard_date_input.push(c),
            1 => self.wizard_amount_input.push(c),
            _ => {}
        }
    }

    pub fn pop_wizard_char(&mut self) {
        self.wizard_error = None;
        match self.wizard_step {
            0 => { self.wizard_date_input.pop(); }
            1 => { self.wizard_amount_input.pop(); }
            _ => {}
        }
    }

    pub fn submit_transaction(&mut self, app_data: &mut crate::context::AppData) -> Result<(), String> {
        use crate::models::{Money, Transaction};
        use time::macros::format_description;

        // Parse date
        let format = format_description!("[year]-[month]-[day]");
        let date = time::Date::parse(&self.wizard_date_input, &format)
            .map_err(|_| "Invalid date format. Use YYYY-MM-DD")?;

        // Parse amount
        let amount_cents: i64 = if self.wizard_amount_input.contains('.') {
            let parts: Vec<&str> = self.wizard_amount_input.split('.').collect();
            if parts.len() != 2 {
                return Err("Invalid amount format. Use XX.XX".into());
            }
            let dollars: i64 = parts[0].parse().map_err(|_| "Invalid dollar amount")?;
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
            let dollars: i64 = self.wizard_amount_input.parse().map_err(|_| "Invalid amount")?;
            if dollars < 0 {
                return Err("Amount must be positive".into());
            }
            dollars * 100
        };

        let transaction = Transaction::new(date, Money::new(amount_cents));

        if let Some(account_name) = &self.selected_account_name {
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

            // Reset wizard
            self.cancel_add_transaction();
            Ok(())
        } else {
            Err("No account selected".into())
        }
    }
}
