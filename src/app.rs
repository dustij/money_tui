use crate::screens::{Screen, handle_screen_input, render_screen};

use ratatui::{Frame, DefaultTerminal};
use crossterm::event::{self, Event, KeyEvent, KeyEventKind, KeyModifiers, KeyCode};

#[derive(Debug)]
pub struct App {
    pub running: bool,
    pub screen: Screen,
}

impl App {
    pub fn new() -> Self {
        Self {
            running: true,
            screen: Screen::Home(Default::default()),
        }
    }

    pub fn run(mut self, mut terminal: DefaultTerminal) -> color_eyre::Result<()> {
        self.running = true;
        while self.running {
            terminal.draw(|frame| self.render(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn render(&mut self, frame: &mut Frame) {
        render_screen(frame, &mut self.screen);
    }

    fn handle_events(&mut self) -> color_eyre::Result<()> {
        match event::read()? {
            Event::Key(key) if key.kind == KeyEventKind::Press => {
                if self.global_key_handler(key) {
                    return Ok(());
                }
                handle_screen_input(&mut self.screen, key);
            }
            _ => {}
        }
        Ok(())
    }

    fn global_key_handler(&mut self, key: KeyEvent) -> bool {
        match (key.modifiers, key.code) {
            (_, KeyCode::Esc | KeyCode::Char('q'))
            | (KeyModifiers::CONTROL, KeyCode::Char('c') | KeyCode::Char('C')) => {
                self.running = false;
                true
            }
            _ => false
        }
    }
}
