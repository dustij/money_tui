use super::NotificationsViewModel;
use crossterm::event::{KeyCode, KeyEvent};

pub fn handle_input(vm: &mut NotificationsViewModel, key: KeyEvent) {
    match key.code {
        KeyCode::Up | KeyCode::Char('k') => vm.previous(),
        KeyCode::Down | KeyCode::Char('j') => vm.next(),
        KeyCode::Enter | KeyCode::Char('l') => {
            // VIEW NOTIFICATION DETAILS
        }
        _ => {}
    }
}
