use crate::puzzle::Puzzle;

const MAX_LIVES: u8 = 4;

struct GameState {
    puzzle: Puzzle,
    found: [bool; 4],
    lives: u8,
}

impl GameState {
    pub fn new() {
        todo!()
    }

    fn load(path: &str) {
        todo!()
    }
}
