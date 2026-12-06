//! Opening book.
//!
//! The lines are the ones the Python edition ships in
//! `src/iago/ai/data/opening_book.json` — original Iago material, reproduced
//! here under this repository's MIT licence (© James HoneyBadger / Honey Badger
//! Universe LLC). They were converted to square indices by
//! `tools/generate_book_table.py`, so nothing is parsed, allocated or read from
//! disk at run time.
//!
//! The native rules re-check every line before it can be played: `tests/book.rs`
//! replays each one from the initial position, and [`lookup`] only returns a
//! move when the recorded history is a genuine prefix of a line. A stale table
//! can therefore miss, but never produce an illegal move.

/// The book covers the standard board only.
pub const BOOK_SIZE: u8 = 8;

/// One named opening line.
#[derive(Clone, Copy, Debug)]
pub struct BookLine {
    pub name: &'static str,
    /// Square indices, alternating Black and White, from the initial position.
    pub moves: &'static [u8],
}

// BEGIN GENERATED — native/engine/tools/generate_book_table.py
/// Every line in the book.
pub const LINES: [BookLine; 16] = [
    BookLine {
        name: "Diagonal d3",
        moves: &[19, 34, 45, 20],
    },
    BookLine {
        name: "Diagonal d3 2",
        moves: &[19, 34, 44, 11],
    },
    BookLine {
        name: "Tiger",
        moves: &[19, 20, 29, 34],
    },
    BookLine {
        name: "Tiger 2",
        moves: &[19, 20, 21, 34],
    },
    BookLine {
        name: "Raccoon",
        moves: &[26, 20, 45, 34],
    },
    BookLine {
        name: "Raccoon 2",
        moves: &[26, 20, 37, 25],
    },
    BookLine {
        name: "Parallel c4",
        moves: &[26, 34, 43, 20],
    },
    BookLine {
        name: "Parallel c4 2",
        moves: &[26, 34, 42, 20],
    },
    BookLine {
        name: "Parallel f5",
        moves: &[37, 43, 18, 29],
    },
    BookLine {
        name: "Parallel f5 2",
        moves: &[37, 43, 26, 38],
    },
    BookLine {
        name: "Horse",
        moves: &[37, 29, 20, 43],
    },
    BookLine {
        name: "Horse 2",
        moves: &[37, 29, 19, 45],
    },
    BookLine {
        name: "Diagonal e6",
        moves: &[44, 29, 18, 43],
    },
    BookLine {
        name: "Diagonal e6 2",
        moves: &[44, 29, 19, 52],
    },
    BookLine {
        name: "Rabbit",
        moves: &[44, 43, 34, 29],
    },
    BookLine {
        name: "Rabbit 2",
        moves: &[44, 43, 26, 45],
    },
];
// END GENERATED

/// Every line in the book, for callers that want to list or validate them.
pub fn lines() -> &'static [BookLine] {
    &LINES
}

fn matches_prefix(line: &BookLine, history: &[u8]) -> bool {
    history.len() <= line.moves.len() && line.moves[..history.len()] == *history
}

/// Book continuation for *history*, if the game is still in the book.
///
/// `history` is the sequence of square indices already played; a caller's move
/// log is the natural source. Only moves that continue a line are offered, so
/// the last move of a line has no continuation.
pub fn lookup(size: u8, history: &[u8]) -> Option<u8> {
    if size != BOOK_SIZE {
        return None;
    }
    LINES
        .iter()
        .find(|line| line.moves.len() > history.len() && matches_prefix(line, history))
        .map(|line| line.moves[history.len()])
}

/// Name of the opening reached by *history*, if it is in the book.
pub fn name_for(size: u8, history: &[u8]) -> Option<&'static str> {
    if size != BOOK_SIZE {
        return None;
    }
    LINES
        .iter()
        .find(|line| matches_prefix(line, history))
        .map(|line| line.name)
}
