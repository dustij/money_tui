use super::{AnnualReportViewModel, Mode, VisualPanel};
use crossterm::event::{KeyCode, KeyEvent};

pub fn handle_input(
    vm: &mut AnnualReportViewModel,
    key: KeyEvent,
    _app_data: &mut crate::context::AppData,
) {
    match vm.mode {
        Mode::Normal => handle_normal_mode(vm, key),
        Mode::Visual => handle_visual_mode(vm, key),
        Mode::YearInput => handle_year_input_mode(vm, key),
    }
}

fn handle_normal_mode(vm: &mut AnnualReportViewModel, key: KeyEvent) {
    match key.code {
        KeyCode::Up | KeyCode::Char('k') => vm.previous_account(),
        KeyCode::Down | KeyCode::Char('j') => vm.next_account(),
        KeyCode::Char('v') => vm.enter_visual_mode(),
        KeyCode::Char('/') => vm.enter_year_input_mode(),
        KeyCode::Esc | KeyCode::Left | KeyCode::Char('h') => {
            crate::context::set_screen(crate::screens::Screen::Home(Default::default()));
        }
        _ => {}
    }
}

fn handle_visual_mode(vm: &mut AnnualReportViewModel, key: KeyEvent) {
    match key.code {
        KeyCode::Left | KeyCode::Char('h') => vm.focus_table(),
        KeyCode::Right | KeyCode::Char('l') => vm.focus_transaction_list(),
        KeyCode::Up | KeyCode::Char('k') => {
            match vm.visual_panel {
                VisualPanel::Table => vm.previous_account(),
                VisualPanel::TransactionList => vm.previous_transaction(),
            }
        }
        KeyCode::Down | KeyCode::Char('j') => {
            match vm.visual_panel {
                VisualPanel::Table => vm.next_account(),
                VisualPanel::TransactionList => vm.next_transaction(),
            }
        }
        KeyCode::Esc | KeyCode::Char('v') => vm.exit_visual_mode(),
        _ => {}
    }
}

fn handle_year_input_mode(vm: &mut AnnualReportViewModel, key: KeyEvent) {
    match key.code {
        KeyCode::Char(c) if c.is_ascii_digit() => vm.push_year_char(c),
        KeyCode::Backspace => vm.pop_year_char(),
        KeyCode::Enter => vm.submit_year(),
        KeyCode::Esc => vm.exit_year_input_mode(),
        _ => {}
    }
}
