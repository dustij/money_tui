use super::{InputMode, NewTransactionViewModel};
use crossterm::event::{KeyCode, KeyEvent};

pub fn handle_input(vm: &mut NewTransactionViewModel, key: KeyEvent) {
    match vm.mode {
        InputMode::Normal => match key.code {
            KeyCode::Left | KeyCode::Char('h') => {
                crate::context::set_screen(crate::screens::Screen::Home(Default::default()))
            }
            KeyCode::Up | KeyCode::Char('k') => vm.previous(),
            KeyCode::Down | KeyCode::Char('j') => vm.next(),
            KeyCode::Char('/') => vm.enter_search_mode(),
            KeyCode::Enter | KeyCode::Char('l') | KeyCode::Right => vm.select_current(),
            _ => {}
        },
        InputMode::Search => match key.code {
            KeyCode::Esc => vm.exit_search_mode(),
            KeyCode::Backspace => vm.pop_search_char(),
            KeyCode::Enter | KeyCode::Right => vm.select_current(),
            KeyCode::Char(c) => vm.push_search_char(c),
            _ => {}
        },
    }
}
