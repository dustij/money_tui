use ratatui::widgets::ListState;

#[derive(Debug)]
pub struct HomeViewModel {
    pub items: Vec<String>,
    pub state: ListState,
}

impl Default for HomeViewModel {
    fn default() -> Self {
        let mut state = ListState::default();
        state.select(Some(0));

        Self {
            items: vec![
                "Add new transaction".into(),
                "Go to Accounts".into(),
                "Go to Notifications".into(),
                "Go to Annual Report".into(),
                "Import from CSV".into(),
                "Export to CSV".into(),
            ],
            state,
        }
    }
}

impl HomeViewModel {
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
