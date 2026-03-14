use ratatui::{DefaultTerminal, Frame};

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::{DefaultTerminal, Frame, buffer::Buffer, layout::Rect, style::Stylize, symbols::border, text::{Line, Text}, widgets::{Block, Paragraph, Widget}};

#[derive(Debug, Default)]
pub struct App {
    counter: u8,
    exit: bool,
}

impl App {
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> color_eyre::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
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
            KeyCode::Left => self.dec_counter(),
            KeyCode::Right => self.inc_counter(),
            _ => {}
        }
    }

    fn dec_counter(&mut self) {
        self.counter -= 1;
    }

    fn inc_counter(&mut self) {
        self.counter += 1;
    }

    fn exit(&mut self) {
        self.exit = true;
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let title = Line::from("Tutorial".bold());
        let instructions = Line::from(vec![
            "Decrement ".into(),
            "<Left> ".blue().bold(),
            "Increment ".into(),
            "<Right> ".blue().bold(),
            "Quit ".into(),
            "<Q>".blue().bold()
        ]);

        let block = Block::bordered()
                    .title(title.centered())
                    .title_bottom(instructions.centered())
                    .border_set(border::THICK);

        let counter_text = Text::from(vec![Line::from(vec![
            "Value: ".into(),
            self.counter.to_string().yellow(),
        ])]);

        Paragraph::new(counter_text)
            .centered()
            .block(block)
            .render(area, buf);
    }
}

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    ratatui::run(|terminal| App::default().run(terminal))
}

// fn app(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
//     loop {
//         terminal.draw(render)?;
//         if crossterm::event::read()?.is_key_press() {
//             break Ok(());
//         }
//     }
// }

// fn render(frame: &mut Frame) {
//     frame.render_widget("hello world", frame.area());
// }

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::style::Style;

    #[test]
    fn render() {
        let app = App::default();
        let mut buf = Buffer::empty(Rect::new(0, 0, 50, 4));
        app.render(buf.area, &mut buf);

        let mut expected = Buffer::with_lines(vec![
            "┏━━━━━━━━━━━━━━━━━━━━Tutorial━━━━━━━━━━━━━━━━━━━━┓",
            "┃                    Value: 0                    ┃",
            "┃                                                ┃",
            "┗━━Decrement <Left> Increment <Right> Quit <Q>━━━┛",
        ]);
        // "Tutorial" bold on row 0
        expected.set_style(Rect::new(21, 0, 8, 1), Style::new().bold());
        // counter "0" yellow on row 1
        expected.set_style(Rect::new(28, 1, 1, 1), Style::new().yellow());
        // "<Left>" blue+bold on row 3
        expected.set_style(Rect::new(13, 3, 7, 1), Style::new().blue().bold());
        // "<Right>" blue+bold on row 3
        expected.set_style(Rect::new(30, 3, 8, 1), Style::new().blue().bold());
        // "<Q>" blue+bold on row 3
        expected.set_style(Rect::new(43, 3, 3, 1), Style::new().blue().bold());

        assert_eq!(buf, expected);
    }

    #[test]
    fn handle_key_event() {
        let mut app = App::default();
        app.handle_key_event(KeyCode::Right.into());
        assert_eq!(app.counter, 1);
        app.handle_key_event(KeyCode::Left.into());
        assert_eq!(app.counter, 0);
        app.handle_key_event(KeyCode::Char('q').into());
        assert_eq!(app.exit, true);
    }
}
