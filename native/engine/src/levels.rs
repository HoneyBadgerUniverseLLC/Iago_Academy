//! Difficulty presets.
//!
//! The presets mirror the Python edition's five settings, but they bound *work*
//! rather than *time*: the portable engine has no clock. Each level carries a
//! node budget and a depth ceiling, and a host that does have a clock (the
//! desktop worker) stops the same search through the cancellation callback when
//! its thinking budget expires. That difference is deliberate and is recorded in
//! `docs/NATIVE-STATUS.md`; the resulting move is not promised to be identical
//! to a timed Python search.
//!
//! Everything is a constant, so a preset costs nothing to read at run time.

use crate::search::Limits;

/// One difficulty setting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Level {
    pub number: u8,
    pub name: &'static str,
    /// Maximum visited nodes. Zero means unlimited.
    pub nodes: u64,
    /// Maximum placement depth.
    pub depth: u8,
    /// Solve exactly when at most this many squares remain.
    pub exact_empties: u8,
    /// Chance in percent of playing a random legal move instead of searching.
    pub random_move_percent: u8,
    /// Score noise added per root move, so weaker play is fallible but repeatable.
    pub noise: i32,
    pub use_book: bool,
    pub description: &'static str,
}

impl Level {
    /// True when the level never searches at all.
    pub const fn is_random(&self) -> bool {
        self.random_move_percent >= 100
    }

    /// Search limits for this level, seeded by the caller.
    pub const fn limits(&self, seed: u64) -> Limits {
        Limits {
            depth: self.depth,
            nodes: self.nodes,
            exact_empties: self.exact_empties,
            noise: self.noise,
            seed,
        }
    }
}

/// The five presets, weakest first.
pub const LEVELS: [Level; 5] = [
    Level {
        number: 1,
        name: "Easy",
        nodes: 0,
        depth: 0,
        exact_empties: 0,
        random_move_percent: 100,
        noise: 0,
        use_book: false,
        description: "Plays a random legal move. Perfect for learning the rules.",
    },
    Level {
        number: 2,
        name: "Medium",
        nodes: 20_000,
        depth: 1,
        exact_empties: 0,
        random_move_percent: 0,
        noise: 90,
        use_book: false,
        description: "Instant greedy evaluation; occasionally overlooks a trap.",
    },
    Level {
        number: 3,
        name: "Hard",
        nodes: 400_000,
        depth: 12,
        exact_empties: 4,
        random_move_percent: 0,
        noise: 18,
        use_book: true,
        description: "Real alpha-beta search with a short thinking budget.",
    },
    Level {
        number: 4,
        name: "Expert",
        nodes: 3_000_000,
        depth: 24,
        exact_empties: 12,
        random_move_percent: 0,
        noise: 0,
        use_book: true,
        description: "Deep search, transposition table and exact endgames.",
    },
    Level {
        number: 5,
        name: "Master",
        nodes: 12_000_000,
        depth: 40,
        exact_empties: 18,
        random_move_percent: 0,
        noise: 0,
        use_book: true,
        description: "Tournament settings: long search with a perfect endgame solver.",
    },
];

/// Highest supported difficulty number.
pub const MAX_DIFFICULTY: u8 = LEVELS.len() as u8;

/// Preset for *number*, clamped into the supported range.
pub const fn get_level(number: u8) -> &'static Level {
    if number >= 1 && number <= MAX_DIFFICULTY {
        &LEVELS[number as usize - 1]
    } else if number < 1 {
        &LEVELS[0]
    } else {
        &LEVELS[MAX_DIFFICULTY as usize - 1]
    }
}

/// Preset names in order, for menus.
pub const DIFFICULTY_NAMES: [&str; 5] = ["Easy", "Medium", "Hard", "Expert", "Master"];
