use super::ImportViewModel;
use crossterm::event::{KeyCode, KeyEvent};

pub fn handle_input(vm: &mut ImportViewModel, key: KeyEvent, app_data: &mut crate::context::AppData) {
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
        KeyCode::Char(c) => {
            vm.push_char(c);
        }
        _ => {}
    }
}
