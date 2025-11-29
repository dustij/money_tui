use super::ExportViewModel;
use crossterm::event::{KeyCode, KeyEvent};

pub fn handle_input(
    vm: &mut ExportViewModel,
    key: KeyEvent,
    _app_data: &mut crate::context::AppData,
) {
    match key.code {
        KeyCode::Esc | KeyCode::Left | KeyCode::Char('h') => {
            crate::context::set_screen(crate::screens::Screen::Home(Default::default()));
        }
        KeyCode::Enter => {
            vm.export_to_csv();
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
