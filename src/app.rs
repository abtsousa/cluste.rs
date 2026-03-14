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

    pub fn try_solve(&mut self, solution: [String; 4]) -> std::option::Option<EndGame> {
        match self.puzzle.check_solution(solution) {
            Some(i) => self.found_group(i as usize),
            None => self.lose_life()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_game_state_load() {
        let state = GameState::load("./test/puzzles/test_puzzle.json").unwrap();
        assert_eq!(state.lives, MAX_LIVES);
        assert_eq!(state.found, [false; 4]);
    }

    #[test]
    fn test_game_state_win() {
        let mut state = GameState::load("./test/puzzles/test_puzzle.json").unwrap();
        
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
        let mut state = GameState::load("./test/puzzles/test_puzzle.json").unwrap();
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
        let mut state = GameState::load("./test/puzzles/test_puzzle.json").unwrap();
        let solution = ["1", "2", "3", "4"].map(|s| s.to_string());
        let res = state.try_solve(solution);
        assert!(res.is_none());
        assert!(state.found[0]);
        assert_eq!(state.lives, MAX_LIVES);
    }

    #[test]
    fn test_game_state_try_solve_incorrect() {
        let mut state = GameState::load("./test/puzzles/test_puzzle.json").unwrap();
        let solution = ["WRONG", "WRONG", "WRONG", "WRONG"].map(|s| s.to_string());
        let res = state.try_solve(solution);
        assert!(res.is_none());
        assert!(!state.found.iter().any(|&x| x));
        assert_eq!(state.lives, MAX_LIVES - 1);
    }
}
