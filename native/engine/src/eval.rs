//! Static position evaluation.
//!
//! An exact integer port of the Python v4.0.1 reference
//! (`src/iago/ai/evaluation.py`). Scores are always from the perspective of the
//! side to move. The weights, the corner tables, the anchored-edge stability
//! walk and both rounding rules are reproduced exactly:
//!
//! * the opening/endgame interpolation truncates towards zero, as Python's
//!   `int()` does, and is evaluated with integer arithmetic that provably
//!   agrees with the float form for every interpolated count;
//! * the near-corner penalties use floor division, as Python's `//` does, which
//!   differs from Rust's truncating division once the penalty is negative.
//!
//! `tests/parity.rs` pins the result against scores recorded from the Python
//! edition, component by component.

use crate::Position;

/// Empty-square counts between which weights are interpolated.
pub const OPENING_EMPTIES: u32 = 48;
/// Empty-square counts at or below which the endgame profile applies.
pub const ENDGAME_EMPTIES: u32 = 12;

/// Bonus added to a decided game so that a win always outranks any static
/// advantage. Matches `evaluation.TERMINAL_BONUS`.
pub const TERMINAL_BONUS: i32 = 100_000_000;

/// Evaluation weights for one phase of the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Weights {
    pub mobility: i32,
    pub potential: i32,
    pub frontier: i32,
    pub corner: i32,
    pub stability: i32,
    pub discs: i32,
    pub parity: i32,
}

/// Opening profile: mobility and structure dominate.
pub const OPENING_WEIGHTS: Weights = Weights {
    mobility: 190,
    potential: 45,
    frontier: 38,
    corner: 240,
    stability: 70,
    discs: 2,
    parity: 0,
};

/// Endgame profile: discs and parity decide the result.
pub const ENDGAME_WEIGHTS: Weights = Weights {
    mobility: 45,
    potential: 10,
    frontier: 12,
    corner: 180,
    stability: 95,
    discs: 28,
    parity: 34,
};

/// Interpolate one weight.
///
/// Python computes `int(end + (open - end) * (empties - 12) / 36)`. The same
/// value is obtained exactly with `(end * 36 + (open - end) * (empties - 12))
/// // 36`, which keeps the hot path free of floating point.
fn blend(end: i32, open: i32, empties: u32) -> i32 {
    (end * 36 + (open - end) * (empties as i32 - ENDGAME_EMPTIES as i32)).div_euclid(36)
}

/// Weight profile for *empties* empty squares.
pub fn weights(empties: u32) -> Weights {
    if empties >= OPENING_EMPTIES {
        return OPENING_WEIGHTS;
    }
    if empties <= ENDGAME_EMPTIES {
        return ENDGAME_WEIGHTS;
    }
    Weights {
        mobility: blend(ENDGAME_WEIGHTS.mobility, OPENING_WEIGHTS.mobility, empties),
        potential: blend(
            ENDGAME_WEIGHTS.potential,
            OPENING_WEIGHTS.potential,
            empties,
        ),
        frontier: blend(ENDGAME_WEIGHTS.frontier, OPENING_WEIGHTS.frontier, empties),
        corner: blend(ENDGAME_WEIGHTS.corner, OPENING_WEIGHTS.corner, empties),
        stability: blend(
            ENDGAME_WEIGHTS.stability,
            OPENING_WEIGHTS.stability,
            empties,
        ),
        discs: blend(ENDGAME_WEIGHTS.discs, OPENING_WEIGHTS.discs, empties),
        parity: blend(ENDGAME_WEIGHTS.parity, OPENING_WEIGHTS.parity, empties),
    }
}

/// Corner, X-square and C-square masks for one board size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CornerTables {
    pub corners: u128,
    pub x_squares: u128,
    pub c_squares: u128,
}

const fn square(size: u8, row: u8, col: u8) -> u128 {
    1u128 << (row as u32 * size as u32 + col as u32)
}

/// Pre-computed corner-related squares, computed at compile time.
pub const fn corner_tables(size: u8) -> CornerTables {
    let last = size - 1;
    CornerTables {
        corners: square(size, 0, 0)
            | square(size, 0, last)
            | square(size, last, 0)
            | square(size, last, last),
        x_squares: square(size, 1, 1)
            | square(size, 1, last - 1)
            | square(size, last - 1, 1)
            | square(size, last - 1, last - 1),
        c_squares: square(size, 0, 1)
            | square(size, 1, 0)
            | square(size, 0, last - 1)
            | square(size, 1, last)
            | square(size, last - 1, 0)
            | square(size, last, 1)
            | square(size, last - 1, last)
            | square(size, last, last - 1),
    }
}

/// Cheap stability estimate: corners plus edge discs anchored to a corner.
///
/// Walks both edges out of every owned corner and counts the unbroken run.
/// True stability analysis is far more expensive; this measures the part that
/// matters most in practice and is what the Python edition scores.
pub fn stability(own: u128, size: u8) -> i32 {
    let n = i32::from(size);
    let mut value = 0;
    for (row, col) in [(0, 0), (0, n - 1), (n - 1, 0), (n - 1, n - 1)] {
        if own & (1u128 << (row * n + col) as u32) == 0 {
            continue;
        }
        value += 6;
        let row_dir = if row == 0 { 1 } else { -1 };
        let col_dir = if col == 0 { 1 } else { -1 };
        for (dr, dc) in [(row_dir, 0), (0, col_dir)] {
            let (mut r, mut c) = (row + dr, col + dc);
            while (0..n).contains(&r) && (0..n).contains(&c) {
                if own & (1u128 << (r * n + c) as u32) == 0 {
                    break;
                }
                value += 2;
                r += dr;
                c += dc;
            }
        }
    }
    value
}

/// Every square in the 8-neighbourhood of *bits*.
pub fn spread(p: Position, bits: u128) -> u128 {
    let mut out = 0;
    for dr in -1..=1 {
        for dc in -1..=1 {
            if dr != 0 || dc != 0 {
                out |= p.shift(bits, dr, dc);
            }
        }
    }
    out
}

/// Exact score for a finished game from the side to move's point of view.
pub fn terminal_score(own_discs: u32, other_discs: u32) -> i32 {
    let difference = own_discs as i32 - other_discs as i32;
    if difference == 0 {
        0
    } else {
        difference * 1000
            + if difference > 0 {
                TERMINAL_BONUS
            } else {
                -TERMINAL_BONUS
            }
    }
}

/// The individual terms of the evaluation, before weighting.
///
/// Exposed so tests can compare each component with the Python reference
/// instead of only the final total, and so the laboratory can explain a score.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Components {
    pub empties: u32,
    pub weights: Weights,
    pub own_moves: u128,
    pub opp_moves: u128,
    /// Legal move difference for the side to move.
    pub mobility: i32,
    /// Difference in opponent discs next to empty squares.
    pub potential: i32,
    /// Difference in discs next to empty squares.
    pub frontier: i32,
    /// Empty corner count at the time of evaluation.
    pub empty_corners: i32,
    /// Corner ownership difference.
    pub corner_value: i32,
    /// X-square difference; only meaningful while a neighbouring corner is empty.
    pub x_penalty: i32,
    /// C-square difference; only meaningful while a neighbouring corner is empty.
    pub c_penalty: i32,
    /// Anchored-edge stability difference.
    pub stable: i32,
    /// Disc difference.
    pub discs: i32,
    /// Parity of the empty count, once the board is nearly full.
    pub parity: i32,
}

impl Components {
    /// Weighted total from the side to move's perspective.
    ///
    /// The near-corner terms are subtracted *after* floor division, because
    /// Python parses `a - x * c * 3 // 4` as `a - ((x * c * 3) // 4)`: binary
    /// subtraction, not unary negation, so the floor applies to the product.
    /// Negating first would differ whenever the product is not a multiple of
    /// the divisor.
    pub fn score(&self) -> i32 {
        let w = self.weights;
        self.mobility * w.mobility + self.potential * w.potential - self.frontier * w.frontier
            + self.corner_value * w.corner
            - (self.x_penalty * w.corner * 3).div_euclid(4)
            - (self.c_penalty * w.corner).div_euclid(3)
            + self.stable * w.stability
            + self.discs * w.discs
            + self.parity * w.parity
    }
}

/// Compute every evaluation term for *p*.
///
/// `own_moves` may be supplied when the caller already holds the legal moves of
/// the side to move (the search always does), saving a move generation per leaf.
pub fn components_with_moves(p: Position, own_moves: Option<u128>) -> Components {
    let size = p.size();
    let full = (1u128 << (u32::from(size) * u32::from(size))) - 1;
    let (own, other) = if p.turn() == crate::Player::Black {
        p.bits()
    } else {
        let (black, white) = p.bits();
        (white, black)
    };
    let occupied = own | other;
    let empty = full & !occupied;
    let empties = empty.count_ones();
    let tables = corner_tables(size);

    let my_moves = own_moves.unwrap_or_else(|| p.legal_moves());
    let opp_moves = p.with_turn(p.turn().opponent()).legal_moves();

    let neighbours = spread(p, empty);
    let empty_corners = (empty & tables.corners).count_ones() as i32;
    let (x_penalty, c_penalty) = if empty_corners > 0 {
        (
            (own & tables.x_squares).count_ones() as i32
                - (other & tables.x_squares).count_ones() as i32,
            (own & tables.c_squares).count_ones() as i32
                - (other & tables.c_squares).count_ones() as i32,
        )
    } else {
        (0, 0)
    };

    Components {
        empties,
        weights: weights(empties),
        own_moves: my_moves,
        opp_moves,
        mobility: my_moves.count_ones() as i32 - opp_moves.count_ones() as i32,
        potential: (neighbours & other).count_ones() as i32
            - (neighbours & own).count_ones() as i32,
        frontier: (own & neighbours).count_ones() as i32 - (other & neighbours).count_ones() as i32,
        empty_corners,
        corner_value: (own & tables.corners).count_ones() as i32
            - (other & tables.corners).count_ones() as i32,
        x_penalty,
        c_penalty,
        stable: stability(own, size) - stability(other, size),
        discs: own.count_ones() as i32 - other.count_ones() as i32,
        // Python: ``1 if empties % 2 else -1`` for ``empties <= 16``, else 0.
        parity: if empties <= 16 {
            if empties % 2 == 1 {
                1
            } else {
                -1
            }
        } else {
            0
        },
    }
}

/// Compute every evaluation term for *p*.
pub fn components(p: Position) -> Components {
    components_with_moves(p, None)
}

/// Static score from the side to move's perspective.
///
/// This is the pure positional score; finished games are scored with
/// [`terminal_score`] instead, exactly as the Python reference separates the
/// two.
pub fn evaluate(p: Position) -> i32 {
    components_with_moves(p, None).score()
}

/// Static score, reusing a legal move mask the caller already computed.
pub fn evaluate_with_moves(p: Position, own_moves: u128) -> i32 {
    components_with_moves(p, Some(own_moves)).score()
}

/// Score from Black's point of view, for a win-probability bar.
pub fn evaluate_for_black(p: Position) -> i32 {
    let raw = evaluate(p);
    if p.turn() == crate::Player::Black {
        raw
    } else {
        -raw
    }
}
