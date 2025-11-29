use super::{ImportViewModel, viewmodel::SearchMode};
use crossterm::event::{KeyCode, KeyEvent};

pub fn handle_input(vm: &mut ImportViewModel, key: KeyEvent, app_data: &mut crate::context::AppData) {
    match vm.search_mode {
        SearchMode::Normal => handle_normal_mode(vm, key, app_data),
        SearchMode::Searching => handle_search_mode(vm, key),
    }
}

fn handle_normal_mode(vm: &mut ImportViewModel, key: KeyEvent, app_data: &mut crate::context::AppData) {
    match key.code {
        KeyCode::Esc => {
            // Go back to home
            crate::context::set_screen(crate::screens::Screen::Home(Default::default()));
        }
        KeyCode::Enter => {
            // Attempt import
            vm.attempt_import(app_data);
        }
        KeyCode::Backspace => {
            vm.pop_char();
        }
        KeyCode::Char('/') => {
            // Enter search mode
            vm.enter_search_mode();
        }
        KeyCode::Char('r') => {
            // Rescan directory
            vm.rescan_files();
        }
        KeyCode::Char(c) => {
            vm.push_char(c);
        }
        _ => {}
    }
}

fn handle_search_mode(vm: &mut ImportViewModel, key: KeyEvent) {
    match key.code {
        KeyCode::Esc => {
            // Clear search and exit to normal mode
            vm.exit_search_mode();
        }
        KeyCode::Up | KeyCode::Char('k') => {
            vm.previous_file();
        }
        KeyCode::Down | KeyCode::Char('j') => {
            vm.next_file();
        }
        KeyCode::Enter => {
            // Select file and populate input
            vm.select_current_file();
        }
        KeyCode::Backspace => {
            vm.pop_search_char();
        }
        KeyCode::Char(c) => {
            vm.push_search_char(c);
        }
        _ => {}
    }
}
