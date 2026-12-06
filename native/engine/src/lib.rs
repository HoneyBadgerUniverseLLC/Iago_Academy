//! Reversi rules for 6, 8 and 10 square boards, plus a portable search engine.
//!
//! No UI, no runtime dependencies, no allocator, no clock. The caller supplies
//! the transposition table, the principal-variation buffer and a cancellation
//! callback, so the same code runs on a desktop and on a constrained target.
#![no_std]
#![forbid(unsafe_code)]

pub mod book;
pub mod eval;
pub mod levels;
pub mod search;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Player {
    Black,
    White,
}
impl Player {
    pub const fn opponent(self) -> Self {
        match self {
            Self::Black => Self::White,
            Self::White => Self::Black,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    InvalidSize,
    InvalidPosition,
    IllegalMove,
    IllegalPass,
    /// A perft depth beyond the documented safe limit was requested.
    DepthTooLarge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Position {
    size: u8,
    black: u128,
    white: u128,
    turn: Player,
}

impl Position {
    pub fn new(size: u8) -> Result<Self, Error> {
        if !matches!(size, 6 | 8 | 10) {
            return Err(Error::InvalidSize);
        }
        let n = u32::from(size);
        let c = n / 2;
        let a = (c - 1) * n + c - 1;
        Self::from_bits(
            size,
            (1 << (a + 1)) | (1 << (a + n)),
            (1 << a) | (1 << (a + n + 1)),
            Player::Black,
        )
    }

    pub fn from_bits(size: u8, black: u128, white: u128, turn: Player) -> Result<Self, Error> {
        if !matches!(size, 6 | 8 | 10) {
            return Err(Error::InvalidSize);
        }
        let full = (1u128 << (u32::from(size) * u32::from(size))) - 1;
        if black & white != 0 || (black | white) & !full != 0 {
            return Err(Error::InvalidPosition);
        }
        Ok(Self {
            size,
            black,
            white,
            turn,
        })
    }
    pub const fn size(self) -> u8 {
        self.size
    }
    pub const fn turn(self) -> Player {
        self.turn
    }
    pub const fn bits(self) -> (u128, u128) {
        (self.black, self.white)
    }
    pub fn score(self) -> (u32, u32) {
        (self.black.count_ones(), self.white.count_ones())
    }
    pub fn disc_at(self, row: u8, col: u8) -> Option<Player> {
        if row >= self.size || col >= self.size {
            return None;
        }
        let bit = 1u128 << (u32::from(row) * u32::from(self.size) + u32::from(col));
        if self.black & bit != 0 {
            Some(Player::Black)
        } else if self.white & bit != 0 {
            Some(Player::White)
        } else {
            None
        }
    }
    pub fn empty_count(self) -> u32 {
        u32::from(self.size).pow(2) - (self.black | self.white).count_ones()
    }
    pub fn with_turn(self, turn: Player) -> Self {
        Self { turn, ..self }
    }
    fn full(self) -> u128 {
        (1u128 << (u32::from(self.size) * u32::from(self.size))) - 1
    }
    fn sides(self) -> (u128, u128) {
        match self.turn {
            Player::Black => (self.black, self.white),
            Player::White => (self.white, self.black),
        }
    }

    // Clip the source column before shifting, so horizontal runs cannot wrap.
    fn shift(self, bits: u128, dr: i32, dc: i32) -> u128 {
        let n = i32::from(self.size);
        let mut edge = 0u128;
        if dc != 0 {
            let col = if dc > 0 { n - 1 } else { 0 };
            for row in 0..n {
                edge |= 1u128 << (row * n + col);
            }
        }
        let bits = bits & !edge;
        let delta = dr * n + dc;
        if delta > 0 {
            (bits << delta) & self.full()
        } else {
            bits >> (-delta)
        }
    }
    fn enemy_run(self, start: u128, enemy: u128, dr: i32, dc: i32) -> u128 {
        let mut run = self.shift(start, dr, dc) & enemy;
        loop {
            let grown = run | (self.shift(run, dr, dc) & enemy);
            if grown == run {
                return run;
            }
            run = grown;
        }
    }
    pub fn legal_moves(self) -> u128 {
        let (own, enemy) = self.sides();
        let empty = self.full() & !(own | enemy);
        let mut moves = 0;
        for dr in -1..=1 {
            for dc in -1..=1 {
                if dr != 0 || dc != 0 {
                    moves |= self.shift(self.enemy_run(own, enemy, dr, dc), dr, dc) & empty;
                }
            }
        }
        moves
    }
    pub fn flips(self, index: u8) -> u128 {
        if u32::from(index) >= u32::from(self.size) * u32::from(self.size) {
            return 0;
        }
        let bit = 1u128 << index;
        let (own, enemy) = self.sides();
        if bit & (own | enemy) != 0 {
            return 0;
        }
        let mut captured = 0;
        for dr in -1..=1 {
            for dc in -1..=1 {
                if dr != 0 || dc != 0 {
                    let run = self.enemy_run(bit, enemy, dr, dc);
                    if self.shift(run, dr, dc) & own != 0 {
                        captured |= run;
                    }
                }
            }
        }
        captured
    }
    pub fn play(self, index: u8) -> Result<Self, Error> {
        let flips = self.flips(index);
        if flips == 0 {
            return Err(Error::IllegalMove);
        }
        let (own, enemy) = self.sides();
        let own = own | (1u128 << index) | flips;
        let enemy = enemy & !flips;
        let (black, white) = match self.turn {
            Player::Black => (own, enemy),
            Player::White => (enemy, own),
        };
        Self::from_bits(self.size, black, white, self.turn.opponent())
    }
    pub fn is_terminal(self) -> bool {
        self.legal_moves() == 0
            && Self {
                turn: self.turn.opponent(),
                ..self
            }
            .legal_moves()
                == 0
    }
    pub fn pass(self) -> Result<Self, Error> {
        if self.legal_moves() != 0 || self.is_terminal() {
            return Err(Error::IllegalPass);
        }
        Ok(Self {
            turn: self.turn.opponent(),
            ..self
        })
    }
}

/// Deepest perft the engine will run without a node budget.
///
/// Depth 6 on an 8×8 board is 8,200 leaves and instantaneous; depth 10 is about
/// 700 million and would stall a machine for minutes, so anything beyond this
/// must go through [`perft_checked`] and a caller that understands the cost.
pub const MAX_PERFT_DEPTH: u8 = 8;

/// Number of leaf positions after depth placements (forced passes do not consume depth).
///
/// Unchecked: prefer [`perft_checked`] in user-facing code.
pub fn perft(position: Position, depth: u8) -> u64 {
    if depth == 0 || position.is_terminal() {
        return 1;
    }
    let mut moves = position.legal_moves();
    if moves == 0 {
        return perft(position.pass().expect("forced pass"), depth);
    }
    let mut total = 0;
    while moves != 0 {
        let index = moves.trailing_zeros() as u8;
        moves &= moves - 1;
        total += perft(position.play(index).expect("legal move"), depth - 1);
    }
    total
}

/// Perft with a depth guard, for anything reachable from a user interface.
pub fn perft_checked(position: Position, depth: u8) -> Result<u64, Error> {
    if depth > MAX_PERFT_DEPTH {
        return Err(Error::DepthTooLarge);
    }
    Ok(perft(position, depth))
}
