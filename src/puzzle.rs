use std::{collections::HashSet, fs, hash::Hash, path::PathBuf};
use rand::seq::SliceRandom;
use serde::{Serialize, Deserialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum PuzzleError {
    #[error("invalid number of unique difficulties")]
    InvalidUniqueDifficulties,
    #[error("repeated words found")]
    RepeatedWordsFound,
    #[error("empty word(s) found")]
    EmptyWordsFound,
    #[error("parsing error: {0}")]
    ParseError(#[from] serde_json::Error),
}

#[derive(Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Difficulty {
    Easy,
    Medium,
    Hard,
    VeryHard,
}

#[derive(Debug, PartialEq, Deserialize)]
struct WordGroup {
    name: String,
    words: [String; 4],
    difficulty: Difficulty,
}

impl WordGroup {
    fn check_solution(&self, solution: &[String; 4]) -> bool {
        let mut a = self.words.clone();
        let mut b = solution.clone();
        a.sort();
        b.sort();
        a == b
    }
}

#[derive(Debug, PartialEq, Deserialize)]
pub struct Puzzle {
    groups: [WordGroup; 4],
}

impl Puzzle {
    fn check_validity(&self) -> color_eyre::Result<(), PuzzleError> {
        fn is_uniq<T: Eq + Hash>(vec: &[T]) -> bool {
            vec.len() == vec.iter().collect::<HashSet<_>>().len()
        }

        let difficulties: Vec<_> = self.groups.iter().map(|g| &g.difficulty).collect();
        if !is_uniq(&difficulties) {
            return Err(PuzzleError::InvalidUniqueDifficulties);
        }

        let mut seen = HashSet::new();
        for word in self.groups.iter().flat_map(|g| g.words.iter()) {
            if word.is_empty() {return Err(PuzzleError::EmptyWordsFound);}
            if !seen.insert(word) {return Err(PuzzleError::RepeatedWordsFound);}
        }
        Ok(())
    }

    fn normalize(&mut self) {
        for group in &mut self.groups {
            group.name = group.name.trim().to_string();
            for word in group.words.iter_mut() {
                *word = word.trim().to_string();
            }
        }
    }

    pub fn load(path: PathBuf) -> color_eyre::Result<Puzzle> {
        let json_string = fs::read_to_string(path)?;
        let groups: [WordGroup; 4] = serde_json::from_str(&json_string)
            .map_err(PuzzleError::ParseError)?;
        let mut puzzle = Puzzle { groups };
        puzzle.normalize();
        puzzle.check_validity()?;
        Ok(puzzle)
    }

    pub fn check_solution(&self, solution: [String; 4]) -> Option<u8> {
        self.groups.iter().position(|g| g.check_solution(&solution)).map(|p| p as u8)
    }

    pub fn all_words(&self) -> Vec<String> {
        let mut words: Vec<String> = self.groups.iter()
            .flat_map(|g| g.words.iter().cloned())
            .collect();
        words.shuffle(&mut rand::rng());
        words
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_puzzle_from_file() {
        let puzzle = Puzzle::load("./test/puzzles/test_puzzle.json".into()).unwrap();
        let expected = Puzzle {
            groups: [
                WordGroup {
                    name: "GROUP 1".to_string(),
                    words: ["1", "2", "3", "4"].map(|s| s.to_string()),
                    difficulty: Difficulty::Easy,
                },
                WordGroup {
                    name: "GROUP 2".to_string(),
                    words: ["A", "B", "C", "D"].map(|s| s.to_string()),
                    difficulty: Difficulty::Medium,
                },
                WordGroup {
                    name: "GROUP 3".to_string(),
                    words: ["ALPHA", "BETA", "GAMMA", "DELTA"].map(|s| s.to_string()),
                    difficulty: Difficulty::Hard,
                },
                WordGroup {
                    name: "GROUP 4".to_string(),
                    words: ["ONE", "TWO", "THREE", "FOUR"].map(|s| s.to_string()),
                    difficulty: Difficulty::VeryHard,
                },
            ],
        };
        assert_eq!(puzzle, expected);
    }

    #[test]
    fn load_puzzle_parse_error() {
        let err = Puzzle::load("./test/puzzles/err_parse.json".into()).unwrap_err();
        assert!(err.downcast_ref::<PuzzleError>().is_some_and(|e| matches!(e, PuzzleError::ParseError(_))));
    }

    #[test]
    fn load_puzzle_duplicate_difficulty() {
        let err = Puzzle::load("./test/puzzles/err_duplicate_difficulty.json".into()).unwrap_err();
        assert!(err.downcast_ref::<PuzzleError>().is_some_and(|e| matches!(e, PuzzleError::InvalidUniqueDifficulties)));
    }

    #[test]
    fn load_puzzle_repeated_words() {
        let err = Puzzle::load("./test/puzzles/err_repeated_words.json".into()).unwrap_err();
        assert!(err.downcast_ref::<PuzzleError>().is_some_and(|e| matches!(e, PuzzleError::RepeatedWordsFound)));
    }

    #[test]
    fn load_puzzle_empty_words() {
        let err = Puzzle::load("./test/puzzles/err_empty_words.json".into()).unwrap_err();
        assert!(err.downcast_ref::<PuzzleError>().is_some_and(|e| matches!(e, PuzzleError::EmptyWordsFound)));
    }

    #[test]
    fn load_puzzle_empty_words2() {
        let err = Puzzle::load("./test/puzzles/err_empty_words2.json".into()).unwrap_err();
        assert!(err.downcast_ref::<PuzzleError>().is_some_and(|e| matches!(e, PuzzleError::EmptyWordsFound)));
    }
}
