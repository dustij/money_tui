use super::HomeViewModel;
use crossterm::event::{KeyCode, KeyEvent};

pub fn handle_input(vm: &mut HomeViewModel, key: KeyEvent) {
    match key.code {
        KeyCode::Up | KeyCode::Char('k') => vm.previous(),
        KeyCode::Down | KeyCode::Char('j') => vm.next(),
        KeyCode::Enter | KeyCode::Char('l') => {
            // SELECT AN ITEM OR NAVIGATE TO ANOTHER SCREEN
        }
        _ => {}
    }
}
