use super::{SearchMode, NewTransactionViewModel};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

pub fn handle_input(vm: &mut NewTransactionViewModel, key: KeyEvent, app_data: &mut crate::context::AppData) {
    match vm.wizard_step {
        0 => handle_account_selection(vm, key),
        1 | 2 => handle_wizard_input(vm, key, app_data),
        _ => {}
    }
}

fn handle_account_selection(vm: &mut NewTransactionViewModel, key: KeyEvent) {
    // Check if we're in search mode
    if vm.search_mode == SearchMode::Searching {
        handle_search_mode_input(vm, key);
        return;
    }

    match key.code {
        KeyCode::Left | KeyCode::Char('h') | KeyCode::Esc => {
            // No need to refresh notifications here as we haven't changed data
            crate::context::set_screen(crate::screens::Screen::Home(Default::default()))
        }
        KeyCode::Up | KeyCode::Char('k') => vm.previous_account(),
        KeyCode::Down | KeyCode::Char('j') => vm.next_account(),
        KeyCode::Char('/') => vm.enter_search_mode(),
        KeyCode::Enter | KeyCode::Char('l') | KeyCode::Right => {
            vm.select_account_and_continue();
        }
        _ => {}
    }
}

fn handle_search_mode_input(vm: &mut NewTransactionViewModel, key: KeyEvent) {
    match key.code {
        KeyCode::Esc => {
            // Clear the search and exit search mode
            vm.clear_search();
            vm.exit_search_mode();
        }
        KeyCode::Backspace => {
            vm.pop_search_char();
        }
        KeyCode::Up | KeyCode::Char('k') => {
            vm.previous_account();
        }
        KeyCode::Down | KeyCode::Char('j') => {
            vm.next_account();
        }
        KeyCode::Enter => {
            // Exit search mode (unfocus search input)
            vm.exit_search_mode();
        }
        KeyCode::Char(c) => {
            vm.push_search_char(c);
        }
        _ => {}
    }
}

fn handle_wizard_input(vm: &mut NewTransactionViewModel, key: KeyEvent, app_data: &mut crate::context::AppData) {
    match (key.modifiers, key.code) {
        // Cancel wizard
        (_, KeyCode::Esc) => {
            vm.cancel_wizard();
        }
        // Navigate between fields, or submit if on last field
        (KeyModifiers::NONE, KeyCode::Tab) => {
            vm.next_wizard_step();
        }
        (KeyModifiers::NONE, KeyCode::Enter) => {
            // If on last field (amount), submit; otherwise go to next field
            if vm.wizard_step == 2 {
                if let Err(err) = vm.submit_transaction(app_data) {
                    vm.wizard_error = Some(err);
                }
            } else {
                vm.next_wizard_step();
            }
        }
        (KeyModifiers::SHIFT, KeyCode::BackTab) => {
            vm.previous_wizard_step();
        }
        // Input handling
        (_, KeyCode::Backspace) => {
            vm.pop_wizard_char();
        }
        (_, KeyCode::Char(c)) => {
            vm.push_wizard_char(c);
        }
        _ => {}
    }
}
