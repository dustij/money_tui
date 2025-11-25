pub mod home;
pub mod accounts;
pub mod notifications;

use ratatui::Frame;
use crossterm::event::KeyEvent;

#[derive(Debug)]
pub enum Screen {
    Home(home::HomeViewModel),
    Accounts(accounts::AccountsViewModel),
    Notifications(notifications::NotificationsViewModel),
}

pub fn render_screen(frame: &mut Frame, screen: &mut Screen) {
    match screen {
        Screen::Home(vm) => home::render(vm, frame),
        Screen::Accounts(vm) => accounts::render(vm, frame),
        Screen::Notifications(vm) => notifications::render(vm, frame),
    }
}

pub fn handle_screen_input(screen: &mut Screen, key: KeyEvent) {
    match screen {
        Screen::Home(vm) => home::handle_input(vm, key),
        Screen::Accounts(vm) => accounts::handle_input(vm, key),
        Screen::Notifications(vm) => notifications::handle_input(vm, key),
    }
}
