use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Layout, Rect},
    style::Stylize,
    symbols::border,
    text::Line,
    widgets::{Block, Paragraph, Widget},
};

use crate::game::GameState;

pub fn draw_game(game: &GameState, words: &[String], area: Rect, buf: &mut Buffer) {
    // Outer block with title and bottom title
    let title = Line::from(" clusters ".bold());
    let hearts = "♡".repeat(game.lives() as usize);
    let bot_title = Line::from(vec![
        " Lives ".into(),
        hearts.red(),
        " ".into(),
    ]);

    let outer_block = Block::bordered()
        .title(title.centered())
        .title_bottom(bot_title.centered())
        .border_set(border::EMPTY);

    let inner_area = outer_block.inner(area);
    outer_block.render(area, buf);

    // Compute largest odd cell size that fits: 4*cell + 3 gaps <= inner dimension
    let gap_w = 1;
    let gap_h = 0;
    let cell_w = {
        let c = (inner_area.width.saturating_sub(gap_w * 3)) / 4;
        if c % 2 == 0 { c.saturating_sub(1) } else { c }
    };
    let cell_h = {
        let c = (inner_area.height.saturating_sub(gap_h * 3)) / 4;
        if c % 2 == 0 { c.saturating_sub(1) } else { c }
    };

    // Grid occupies exactly 4*cell + 3 gaps; center the remainder in inner_area
    let grid_w = cell_w * 4 + gap_w * 3;
    let grid_h = cell_h * 4 + gap_h * 3;
    let grid_area = Rect {
        x: inner_area.x + (inner_area.width.saturating_sub(grid_w)) / 2,
        y: inner_area.y + (inner_area.height.saturating_sub(grid_h)) / 2,
        width: grid_w,
        height: grid_h,
    };

    // 4x4 grid layout
    let rows = Layout::vertical([Constraint::Length(cell_h); 4]).spacing(gap_h).split(grid_area);

    for (row_idx, &row_area) in rows.iter().enumerate() {
        let cols = Layout::horizontal([Constraint::Length(cell_w); 4]).spacing(gap_w).split(row_area);

        for (col_idx, &cell_area) in cols.iter().enumerate() {
            let word_idx = row_idx * 4 + col_idx;
            let word: &str = words.get(word_idx).map(|w| w.as_str()).unwrap_or("");

            let cell_block = Block::bordered().border_set(border::THICK);
            let inner = cell_block.inner(cell_area);
            cell_block.render(cell_area, buf);

            let mid = inner.centered_vertically(Constraint::Length(1));
            Paragraph::new(word).centered().render(mid, buf);
        }
    }
}
