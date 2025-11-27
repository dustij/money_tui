pub mod accounts;
pub mod home;
pub mod new_transaction;
pub mod notifications;

use crossterm::event::KeyEvent;
use ratatui::Frame;

#[derive(Debug)]
pub enum Screen {
    Home(home::HomeViewModel),
    NewTransaction(new_transaction::NewTransactionViewModel),
    Accounts(accounts::AccountsViewModel),
    Notifications(notifications::NotificationsViewModel),
}

pub fn render_screen(frame: &mut Frame, screen: &mut Screen) {
    match screen {
        Screen::Home(vm) => home::render(vm, frame),
        Screen::NewTransaction(vm) => new_transaction::render(vm, frame),
        Screen::Accounts(vm) => accounts::render(vm, frame),
        Screen::Notifications(vm) => notifications::render(vm, frame),
    }
}

pub fn handle_screen_input(screen: &mut Screen, key: KeyEvent) {
    match screen {
        Screen::Home(vm) => home::handle_input(vm, key),
        Screen::NewTransaction(vm) => new_transaction::handle_input(vm, key),
        Screen::Accounts(vm) => accounts::handle_input(vm, key),
        Screen::Notifications(vm) => notifications::handle_input(vm, key),
    }
}
