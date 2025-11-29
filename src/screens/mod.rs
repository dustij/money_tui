pub mod accounts;
pub mod annual_report;
pub mod export;
pub mod home;
pub mod import;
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
    Import(import::ImportViewModel),
    Export(export::ExportViewModel),
    AnnualReport(annual_report::AnnualReportViewModel),
}

pub fn render_screen(frame: &mut Frame, screen: &mut Screen, app_data: &crate::context::AppData) {
    match screen {
        Screen::Home(vm) => home::render(vm, frame, app_data),
        Screen::NewTransaction(vm) => {
            // Pass accounts data to avoid mutex deadlock
            let accounts = app_data.accounts.iter().cloned().collect();
            vm.init_accounts(accounts);
            new_transaction::render(vm, frame)
        },
        Screen::Accounts(vm) => {
            // Pass accounts data to avoid mutex deadlock
            let accounts = app_data.accounts.iter().cloned().collect();
            vm.init_accounts(accounts);
            accounts::render(vm, frame)
        },
        Screen::Notifications(vm) => notifications::render(vm, frame, app_data),
        Screen::Import(vm) => import::render(vm, frame),
        Screen::Export(vm) => {
            // Pass accounts data to avoid mutex deadlock
            let accounts = app_data.accounts.iter().cloned().collect();
            vm.init_accounts(accounts);
            export::render(vm, frame)
        },
        Screen::AnnualReport(vm) => {
            // Pass accounts data to avoid mutex deadlock
            let accounts = app_data.accounts.iter().cloned().collect();
            vm.init_accounts(accounts);
            annual_report::render(vm, frame)
        },
    }
}

pub fn handle_screen_input(screen: &mut Screen, key: KeyEvent, app_data: &mut crate::context::AppData) {
    match screen {
        Screen::Home(vm) => home::handle_input(vm, key, app_data),
        Screen::NewTransaction(vm) => new_transaction::handle_input(vm, key, app_data),
        Screen::Accounts(vm) => accounts::handle_input(vm, key, app_data),
        Screen::Notifications(vm) => notifications::handle_input(vm, key, app_data),
        Screen::Import(vm) => import::handle_input(vm, key, app_data),
        Screen::Export(vm) => export::handle_input(vm, key, app_data),
        Screen::AnnualReport(vm) => annual_report::handle_input(vm, key, app_data),
    }
}
