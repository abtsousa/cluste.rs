use crate::puzzle::Puzzle;

const MAX_LIVES: u8 = 4;

enum EndGame {
    Win,
    Lose
}

struct GameState {
    puzzle: Puzzle,
    found: [bool; 4],
    lives: u8,
}

impl GameState {
    pub fn new() {
        todo!()
    }

    fn load(path: &str) -> color_eyre::Result<Self> {
        Ok(GameState {
            puzzle: Puzzle::load(path)?,
            found: [false; 4],
            lives: MAX_LIVES
        })
    }

    fn found_group(&mut self, index: usize) -> Option<EndGame> {
        assert!(index < 4);
        self.found[index] = true;
        if self.found.into_iter().all(|x| x) {
            return Some(EndGame::Win)
        }
        None
    }

    fn lose_life(&mut self) -> Option<EndGame> {
        self.lives = self.lives.saturating_sub(1);
        if self.lives <= 0 {
            return Some(EndGame::Lose)
        }
        None
    }

    fn try_solve(&mut self, solution: [String; 4]) -> std::option::Option<EndGame> {
        match self.puzzle.check_solution(solution) {
            Some(i) => self.found_group(i as usize),
            None => self.lose_life()
        }
    }
}
