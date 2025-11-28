use super::{NotificationsViewModel, ViewMode};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

pub fn handle_input(vm: &mut NotificationsViewModel, key: KeyEvent, app_data: &mut crate::context::AppData) {
    match vm.view_mode {
        ViewMode::ViewNotifications => handle_view_mode(vm, key, app_data),
        ViewMode::AddTransaction => handle_wizard_mode(vm, key, app_data),
    }
}

fn handle_view_mode(vm: &mut NotificationsViewModel, key: KeyEvent, app_data: &mut crate::context::AppData) {
    let notification_count = app_data.notifications.len();

    match key.code {
        KeyCode::Up | KeyCode::Char('k') => vm.next_account(notification_count),
        KeyCode::Down | KeyCode::Char('j') => vm.previous_account(notification_count),
        KeyCode::Left | KeyCode::Char('h') | KeyCode::Esc => {
            // Refresh notifications before going back to home
            app_data.refresh_notifications();
            crate::context::set_screen(crate::screens::Screen::Home(Default::default()))
        }
        KeyCode::Enter | KeyCode::Right | KeyCode::Char('l') => {
            // Get the selected notification and start transaction wizard
            if let Some(selected_idx) = vm.account_list_state.selected() {
                if let Some(notification) = app_data.notifications.get(selected_idx) {
                    vm.start_add_transaction(notification.account_name.clone(), selected_idx);
                }
            }
        }
        _ => {}
    }
}

fn handle_wizard_mode(vm: &mut NotificationsViewModel, key: KeyEvent, app_data: &mut crate::context::AppData) {
    match (key.modifiers, key.code) {
        // Cancel wizard
        (_, KeyCode::Esc) => {
            vm.cancel_add_transaction();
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
