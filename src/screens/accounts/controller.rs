use super::{AccountsViewModel, DetailMode, Panel, SearchMode};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

pub fn handle_input(vm: &mut AccountsViewModel, key: KeyEvent, app_data: &mut crate::context::AppData) {
    // Handle based on detail mode
    match vm.detail_mode {
        DetailMode::ViewTransactions => handle_view_mode(vm, key, app_data),
        DetailMode::AddTransaction => handle_transaction_wizard_mode(vm, key, app_data),
        DetailMode::AddAccount => handle_account_wizard_mode(vm, key, app_data),
    }
}

fn handle_view_mode(vm: &mut AccountsViewModel, key: KeyEvent, app_data: &mut crate::context::AppData) {
    match vm.active_panel {
        Panel::AccountList => handle_account_list_input(vm, key, app_data),
        Panel::AccountDetail => handle_detail_input(vm, key, app_data),
    }
}

fn handle_account_list_input(vm: &mut AccountsViewModel, key: KeyEvent, app_data: &mut crate::context::AppData) {
    // Check if we're in search mode
    if vm.search_mode == SearchMode::Searching {
        handle_search_mode_input(vm, key);
        return;
    }

    match key.code {
        KeyCode::Up | KeyCode::Char('k') => vm.previous_account(),
        KeyCode::Down | KeyCode::Char('j') => vm.next_account(),
        KeyCode::Left | KeyCode::Char('h') | KeyCode::Esc => {
            // Refresh notifications before going back to home
            app_data.refresh_notifications();
            crate::context::set_screen(crate::screens::Screen::Home(Default::default()))
        }
        KeyCode::Right | KeyCode::Char('l') | KeyCode::Enter => {
            vm.focus_right();
        }
        KeyCode::Char('/') => {
            // Enter search mode
            vm.enter_search_mode();
        }
        KeyCode::Char('n') => {
            // Quick add transaction - focus right and start wizard if account selected
            if vm.selected_account().is_some() {
                vm.focus_right();
                vm.start_add_transaction();
            }
        }
        KeyCode::Char('a') => {
            // Add new account - start the add account wizard
            vm.start_add_account();
        }
        KeyCode::Char('d') => {
            // Delete selected account
            vm.delete_selected_account(app_data);
        }
        _ => {}
    }
}

fn handle_search_mode_input(vm: &mut AccountsViewModel, key: KeyEvent) {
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
            // Exit search mode and keep the filtered results
            vm.exit_search_mode();
        }
        KeyCode::Char(c) => {
            vm.push_search_char(c);
        }
        _ => {}
    }
}

fn handle_detail_input(vm: &mut AccountsViewModel, key: KeyEvent, app_data: &mut crate::context::AppData) {
    match key.code {
        KeyCode::Up | KeyCode::Char('k') => vm.previous_transaction(),
        KeyCode::Down | KeyCode::Char('j') => vm.next_transaction(),
        KeyCode::Left | KeyCode::Char('h') => {
            vm.focus_left();
        }
        KeyCode::Char('n') => {
            vm.start_add_transaction();
        }
        KeyCode::Char('d') => {
            // Delete selected transaction
            vm.delete_selected_transaction(app_data);
        }
        KeyCode::Esc => {
            vm.focus_left();
        }
        _ => {}
    }
}

fn handle_transaction_wizard_mode(vm: &mut AccountsViewModel, key: KeyEvent, app_data: &mut crate::context::AppData) {
    match (key.modifiers, key.code) {
        // Cancel wizard
        (_, KeyCode::Esc) => {
            vm.cancel_add_transaction();
        }
        // Submit transaction
        (KeyModifiers::CONTROL, KeyCode::Char('s') | KeyCode::Char('S')) => {
            if let Err(err) = vm.submit_transaction(app_data) {
                // Display error in the UI
                vm.wizard_error = Some(err);
            }
        }
        // Navigate between fields, or submit if on last field
        (KeyModifiers::NONE, KeyCode::Tab) => {
            vm.next_wizard_step();
        }
        (KeyModifiers::NONE, KeyCode::Enter) => {
            // If on last field (amount), submit; otherwise go to next field
            if vm.wizard_step == 1 {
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

fn handle_account_wizard_mode(vm: &mut AccountsViewModel, key: KeyEvent, app_data: &mut crate::context::AppData) {
    match (key.modifiers, key.code) {
        // Cancel wizard
        (_, KeyCode::Esc) => {
            vm.cancel_add_account();
        }
        // Navigate between fields or submit
        (KeyModifiers::NONE, KeyCode::Tab) => {
            vm.next_account_wizard_step();
        }
        (KeyModifiers::SHIFT, KeyCode::BackTab) => {
            vm.previous_account_wizard_step();
        }
        (KeyModifiers::NONE, KeyCode::Enter) => {
            // If on last field (kind), submit; otherwise go to next field
            if vm.account_wizard_step == 1 {
                if let Err(err) = vm.submit_account(app_data) {
                    vm.account_error = Some(err);
                }
            } else {
                vm.next_account_wizard_step();
            }
        }
        // Navigation in kind selector
        (_, KeyCode::Up | KeyCode::Char('k')) if vm.account_wizard_step == 1 => {
            vm.previous_account_kind();
        }
        (_, KeyCode::Down | KeyCode::Char('j')) if vm.account_wizard_step == 1 => {
            vm.next_account_kind();
        }
        // Input handling for name field
        (_, KeyCode::Backspace) if vm.account_wizard_step == 0 => {
            vm.pop_account_name_char();
        }
        (_, KeyCode::Char(c)) if vm.account_wizard_step == 0 && !matches!(key.modifiers, KeyModifiers::CONTROL) => {
            vm.push_account_name_char(c);
        }
        _ => {}
    }
}
