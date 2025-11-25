use ratatui::widgets::ListState;

#[derive(Debug)]
pub struct AccountsViewModel {
    pub items: Vec<String>,
    pub state: ListState,
}

impl Default for AccountsViewModel {
    fn default() -> Self {
        let mut state = ListState::default();
        state.select(Some(0));

        Self {
            items: vec![
                "Checking Account".into(),
                "Savings Account".into(),
                "Credit Card".into(),
            ],
            state,
        }
    }
}

impl AccountsViewModel {
    pub fn next(&mut self) {
        let i = self.state.selected().unwrap_or(0);
        let next = (i + 1) % self.items.len();
        self.state.select(Some(next));
    }

    pub fn previous(&mut self) {
        let i = self.state.selected().unwrap_or(0);
        let prev = if i == 0 { self.items.len() - 1 } else { i - 1 };
        self.state.select(Some(prev));
    }
}
