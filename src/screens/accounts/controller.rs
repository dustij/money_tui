use super::AccountsViewModel;
use crossterm::event::{KeyCode, KeyEvent};

pub fn handle_input(vm: &mut AccountsViewModel, key: KeyEvent) {
    match key.code {
        KeyCode::Up | KeyCode::Char('k') => vm.previous(),
        KeyCode::Down | KeyCode::Char('j') => vm.next(),
        KeyCode::Left | KeyCode::Char('h') => {
            // Back to home
            crate::context::set_screen(crate::screens::Screen::Home(Default::default()))
        }
        KeyCode::Enter | KeyCode::Char('l') | KeyCode::Right => {
            // SELECT AN ACCOUNT
        }
        _ => {}
    }
}
