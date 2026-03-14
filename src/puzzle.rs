enum Difficulty {
    Easy,
    Medium,
    Hard,
    VeryHard,
}

const MAX_LIVES: u8 = 4;

struct WordGroup {
    words: [String; 4],
    difficulty: Difficulty,
    found: bool,
}

struct PuzzleState {
    groups: [WordGroup; 4],
    lives: u8,
}

impl Puzzle {
    pub fn load(path: &str) -> color_eyre::Result<()> {
        todo!()
    }
}
