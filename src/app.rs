use crate::{
    context::{self, AppState},
    persistence,
    screens::{handle_screen_input, render_screen, Screen},
};

use ratatui::{Frame, DefaultTerminal};
use crossterm::event::{self, Event, KeyEvent, KeyEventKind, KeyModifiers, KeyCode};

#[derive(Debug)]
pub struct App;

impl App {
    pub fn new() -> Self {
        let mut initial_data = context::AppData::new();

        match persistence::load_data() {
            Ok(persisted) => {
                initial_data.accounts = persisted.accounts;
                initial_data.refresh_notifications();
            }
            Err(e) => {
                eprintln!("Warning: Failed to load data: {}", e);
                eprintln!("Starting with empty state.");
            }
        }

        context::provide_app_state(AppState {
            running: true,
            screen: Screen::Home(Default::default()),
            data: initial_data,
        });

        Self
    }

    pub fn run(mut self, mut terminal: DefaultTerminal) -> color_eyre::Result<()> {
        while context::with_state(|state| state.running) {
            terminal.draw(|frame| self.render(frame))?;
            self.handle_events()?;
        }

        self.save_on_quit();

        Ok(())
    }

    fn save_on_quit(&self) {
        context::with_state(|state| {
            let persisted_data = persistence::PersistedData::new(
                state.data.accounts.clone()
            );

            // Create backup if data was modified during session
            if state.data.is_modified() {
                if let Err(e) = persistence::create_backup(&persisted_data) {
                    eprintln!("Warning: Failed to create backup: {}", e);
                }
            }

            // Always save current state
            if let Err(e) = persistence::save_data(&persisted_data) {
                eprintln!("Error: Failed to save data: {}", e);
                eprintln!("Your changes may not be persisted!");
            }
        });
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
