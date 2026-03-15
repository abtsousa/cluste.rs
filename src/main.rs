use std::path::PathBuf;
use crate::app::App;

mod app;
mod puzzle;
mod game;
mod ui;

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;

    let puzzle_path: Option<PathBuf> = std::env::args().nth(1).map(PathBuf::from);
    let mut app = App::new(puzzle_path)?;

    ratatui::run(|terminal| app.run(terminal))
}
