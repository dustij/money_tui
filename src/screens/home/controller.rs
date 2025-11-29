use super::HomeViewModel;
use crate::{context, screens::Screen};
use crossterm::event::{KeyCode, KeyEvent};

pub fn handle_input(vm: &mut HomeViewModel, key: KeyEvent, _app_data: &mut crate::context::AppData) {
    match key.code {
        KeyCode::Up | KeyCode::Char('k') => vm.previous(),
        KeyCode::Down | KeyCode::Char('j') => vm.next(),
        KeyCode::Left | KeyCode::Char('h') => {
            // Go "back" to home, but if we're already here just keep the focus.
            context::set_screen(Screen::Home(Default::default()))
        }
        KeyCode::Enter | KeyCode::Char('l') | KeyCode::Right => {
            // SELECT AN ITEM OR NAVIGATE TO ANOTHER SCREEN
            match vm.state.selected() {
                Some(0) => context::set_screen(Screen::NewTransaction(Default::default())),
                Some(1) => context::set_screen(Screen::Accounts(Default::default())),
                Some(2) => context::set_screen(Screen::Notifications(Default::default())),
                Some(3) => context::set_screen(Screen::AnnualReport(Default::default())),
                Some(4) => context::set_screen(Screen::Import(Default::default())),
                Some(5) => context::set_screen(Screen::Export(Default::default())),
                _ => {}
            }
        }
        _ => {}
    }
}
