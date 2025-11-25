use ratatui::widgets::ListState;

#[derive(Debug)]
pub struct NotificationsViewModel {
    pub items: Vec<String>,
    pub state: ListState,
}

impl Default for NotificationsViewModel {
    fn default() -> Self {
        let mut state = ListState::default();
        state.select(Some(0));

        Self {
            items: vec![
                "Bill due: Electricity - $120".into(),
                "Payment received: Salary".into(),
                "Reminder: Rent due in 3 days".into(),
            ],
            state,
        }
    }
}

impl NotificationsViewModel {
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
