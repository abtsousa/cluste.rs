use std::path::PathBuf;
use crate::game::GameState;
use crate::ui;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::{DefaultTerminal, Frame, buffer::Buffer, layout::{Margin, Rect}, widgets::Widget};

#[derive(Default)]
pub enum CurrentScreen {
    //Menu,
    #[default]
    Game,
    //GameOver,
}

pub struct App {
    current_screen: CurrentScreen,
    game_state: GameState,
    words: Vec<String>,
    exit: bool,
}

impl App {
    pub fn new(path: Option<PathBuf>) -> color_eyre::Result<Self> {
        let game_state = match path {
            Some(p) => GameState::load(p)?,
            None => GameState::new()?,
        };
        let words = game_state.words();
        Ok(App {
            current_screen: CurrentScreen::Game,
            game_state,
            words,
            exit: false,
        })
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> color_eyre::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        let area = frame.area().inner(Margin::new(1, 1));
        frame.render_widget(self, area);
    }

    fn handle_events(&mut self) -> color_eyre::Result<()> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                self.handle_key_event(key_event)
            }
            _ => {}
        };
        Ok(())
    }

    fn handle_key_event(&mut self, key_event: event::KeyEvent) {
        match key_event.code {
            KeyCode::Char('q') => self.exit(),
            _ => {}
        }
    }

    fn exit(&mut self) {
        self.exit = true;
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        ui::draw_game(&self.game_state, &self.words, area, buf);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handle_key_exit() {
        let mut app = App::new(Some("./test/puzzles/test_puzzle.json".into())).unwrap();
        app.handle_key_event(KeyCode::Char('q').into());
        assert!(app.exit);
    }
}
