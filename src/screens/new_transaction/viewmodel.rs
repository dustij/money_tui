use ratatui::widgets::ListState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    Normal,
    Search,
}

#[derive(Debug)]
pub struct NewTransactionViewModel {
    pub accounts: Vec<String>,
    pub filtered: Vec<String>,
    pub input: String,
    pub mode: InputMode,
    pub state: ListState,
}

impl Default for NewTransactionViewModel {
    fn default() -> Self {
        let mut state = ListState::default();
        state.select(Some(0));

        let accounts = vec![
            "Checking Account".into(),
            "Savings Account".into(),
            "Credit Card".into(),
            "Travel Fund".into(),
            "Business Account".into(),
        ];

        Self {
            filtered: accounts.clone(),
            accounts,
            input: String::new(),
            mode: InputMode::Normal,
            state,
        }
    }
}

impl NewTransactionViewModel {
    pub fn next(&mut self) {
        let len = self.filtered.len().max(1);
        let i = self.state.selected().unwrap_or(0);
        let next = (i + 1) % len;
        self.state.select(Some(next));
    }

    pub fn previous(&mut self) {
        let len = self.filtered.len().max(1);
        let i = self.state.selected().unwrap_or(0);
        let prev = if i == 0 { len - 1 } else { i - 1 };
        self.state.select(Some(prev));
    }

    pub fn enter_search_mode(&mut self) {
        self.mode = InputMode::Search;
    }

    pub fn exit_search_mode(&mut self) {
        self.mode = InputMode::Normal;
    }

    pub fn push_search_char(&mut self, c: char) {
        self.input.push(c);
        self.refilter();
    }

    pub fn pop_search_char(&mut self) {
        self.input.pop();
        self.refilter();
    }

    pub fn select_current(&mut self) {
        if let Some(idx) = self.state.selected() {
            if let Some(account) = self.filtered.get(idx) {
                self.input = account.clone();
                // After picking an account, go back to normal mode for navigation.
                self.mode = InputMode::Normal;
            }
        }
    }

    fn refilter(&mut self) {
        if self.input.is_empty() {
            self.filtered = self.accounts.clone();
        } else {
            self.filtered = self
                .accounts
                .iter()
                .filter(|acct| fuzzy_match(&self.input, acct))
                .cloned()
                .collect();
        }
        if self.filtered.is_empty() {
            self.state.select(None);
        } else {
            let idx = self.state.selected().unwrap_or(0).min(self.filtered.len() - 1);
            self.state.select(Some(idx));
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
    for ch in candidate.to_lowercase().chars() {
        if Some(ch) == current {
            current = q_chars.next();
            if current.is_none() {
                return true;
            }
        }
    }
    current.is_none()
}
