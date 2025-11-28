use crate::{
    context::{self, AppState},
    screens::{handle_screen_input, render_screen, Screen},
};

use ratatui::{Frame, DefaultTerminal};
use crossterm::event::{self, Event, KeyEvent, KeyEventKind, KeyModifiers, KeyCode};

#[derive(Debug)]
pub struct App;

impl App {
    pub fn new() -> Self {
        context::provide_app_state(AppState {
            running: true,
            screen: Screen::Home(Default::default()),
            data: context::AppData::with_test_data(),
        });
        Self
    }

    pub fn run(mut self, mut terminal: DefaultTerminal) -> color_eyre::Result<()> {
        while context::with_state(|state| state.running) {
            terminal.draw(|frame| self.render(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn render(&mut self, frame: &mut Frame) {
        context::with_state(|state| render_screen(frame, &mut state.screen, &state.data));
    }

    fn handle_events(&mut self) -> color_eyre::Result<()> {
        match event::read()? {
            Event::Key(key) if key.kind == KeyEventKind::Press => {
                if self.global_key_handler(key) {
                    return Ok(());
                }
                context::with_state(|state| handle_screen_input(&mut state.screen, key, &mut state.data));
            }
            _ => {}
        }
        Ok(())
    }

    fn global_key_handler(&mut self, key: KeyEvent) -> bool {
        match (key.modifiers, key.code) {
            (_, KeyCode::Char('q'))
            | (KeyModifiers::CONTROL, KeyCode::Char('c') | KeyCode::Char('C')) => {
                context::stop_app();
                true
            }
            _ => false
        }
    }
}
