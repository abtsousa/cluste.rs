use std::path::PathBuf;
use rand::seq::IteratorRandom;
use crate::puzzle::Puzzle;

const MAX_LIVES: u8 = 4;

pub enum EndGame {
    Win,
    Lose
}

pub struct GameState {
    puzzle: Puzzle,
    found: [bool; 4],
    lives: u8,
}

impl GameState {
    pub fn new() -> color_eyre::Result<Self> {
        use std::fs;

        let puzzles_dir = "./puzzles";
        let puzzles = fs::read_dir(puzzles_dir)
            .expect("Failed to read puzzles directory");

        // Load random puzzle
        let random_puzzle = puzzles.choose(&mut rand::rng()).unwrap().unwrap().path();
        GameState::load(random_puzzle)
    }

    pub fn load(path: PathBuf) -> color_eyre::Result<Self> {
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

    pub fn try_solve(&mut self, solution: [String; 4]) -> std::option::Option<EndGame> {
        match self.puzzle.check_solution(solution) {
            Some(i) => self.found_group(i as usize),
            None => self.lose_life()
        }
    }

    // Getters
    pub fn found_total(&self) -> u8 {
        self.found.into_iter().filter(|&x| x).count() as u8
    }

    pub fn lives(&self) -> u8 {
        self.lives
    }

    pub fn words(&self) -> Vec<String> {
        self.puzzle.all_words()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_game_state_load() {
        let state = GameState::load("./test/puzzles/test_puzzle.json".into()).unwrap();
        assert_eq!(state.lives, MAX_LIVES);
        assert_eq!(state.found, [false; 4]);
    }

    #[test]
    fn test_game_state_win() {
        let mut state = GameState::load("./test/puzzles/test_puzzle.json".into()).unwrap();

        let solutions = [
            ["1", "2", "3", "4"],
            ["A", "B", "C", "D"],
            ["ALPHA", "BETA", "GAMMA", "DELTA"],
            ["ONE", "TWO", "THREE", "FOUR"],
        ];

        for (i, sol) in solutions.iter().enumerate() {
            let res = state.try_solve(sol.map(|s| s.to_string()));
            if i == 3 {
                assert!(matches!(res, Some(EndGame::Win)));
            } else {
                assert!(res.is_none());
            }
        }
    }

    #[test]
    fn test_game_state_lose() {
        let mut state = GameState::load("./test/puzzles/test_puzzle.json".into()).unwrap();
        let wrong_sol = ["WRONG", "WRONG", "WRONG", "RONG"].map(|s| s.to_string());

        for _ in 0..MAX_LIVES - 1 {
            let res = state.try_solve(wrong_sol.clone());
            assert!(res.is_none());
        }

        let res = state.try_solve(wrong_sol);
        assert!(matches!(res, Some(EndGame::Lose)));
        assert_eq!(state.lives, 0);
    }

    #[test]
    fn test_game_state_try_solve_correct() {
        let mut state = GameState::load("./test/puzzles/test_puzzle.json".into()).unwrap();
        let solution = ["1", "2", "3", "4"].map(|s| s.to_string());
        let res = state.try_solve(solution);
        assert!(res.is_none());
        assert!(state.found[0]);
        assert_eq!(state.lives, MAX_LIVES);
    }

    #[test]
    fn test_game_state_try_solve_incorrect() {
        let mut state = GameState::load("./test/puzzles/test_puzzle.json".into()).unwrap();
        let solution = ["WRONG", "WRONG", "WRONG", "WRONG"].map(|s| s.to_string());
        let res = state.try_solve(solution);
        assert!(res.is_none());
        assert!(!state.found.iter().any(|&x| x));
        assert_eq!(state.lives, MAX_LIVES - 1);
    }
}
