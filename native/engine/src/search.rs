//! Allocation-free, deterministic baseline search. The caller supplies a
//! cancellation callback (and may include a clock or atomic flag in it).
use crate::{Player, Position};

const WIN: i32 = 100_000;
const INF: i32 = 1_000_000;

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// Maximum normal placement depth. The exact-endgame threshold may extend it.
    pub depth: u8,
    /// Maximum visited nodes. Zero means no node limit.
    pub nodes: u64,
    /// Attempt an exact solve when at most this many squares remain.
    pub exact_empties: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outcome {
    pub best: Option<u8>,
    pub score: i32,
    pub depth: u8,
    pub nodes: u64,
    pub exact: bool,
    pub interrupted: bool,
}

fn difference(p: Position) -> i32 {
    let (b, w) = p.score();
    let v = b as i32 - w as i32;
    if p.turn() == Player::Black {
        v
    } else {
        -v
    }
}

fn terminal(p: Position) -> i32 {
    let d = difference(p);
    d.signum() * WIN + d
}

/// Integer-only evaluation; intentionally a baseline, not yet Python weight parity.
pub fn evaluate(p: Position) -> i32 {
    if p.is_terminal() {
        return terminal(p);
    }
    let (own, other) = if p.turn() == Player::Black {
        p.bits()
    } else {
        let (b, w) = p.bits();
        (w, b)
    };
    let n = u32::from(p.size());
    let corners = 1 | (1u128 << (n - 1)) | (1u128 << (n * (n - 1))) | (1u128 << (n * n - 1));
    let corner_diff = (own & corners).count_ones() as i32 - (other & corners).count_ones() as i32;
    let mobility = p.legal_moves().count_ones() as i32
        - p.with_turn(p.turn().opponent()).legal_moves().count_ones() as i32;
    let disc_weight = if p.empty_count() <= 12 { 24 } else { 2 };
    64 * mobility + 480 * corner_diff + disc_weight * difference(p)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Bound {
    Exact,
    Lower,
    Upper,
}

/// Caller-provided, bounded transposition storage. Full position equality
/// prevents hash collisions from becoming false hits.
#[derive(Clone, Copy)]
pub struct Entry {
    position: Position,
    depth: u8,
    score: i32,
    bound: Bound,
    best: Option<u8>,
}

fn slot(p: Position, len: usize) -> usize {
    let (b, w) = p.bits();
    let mut h = (b as u64)
        ^ ((b >> 64) as u64).rotate_left(13)
        ^ (w as u64).rotate_left(29)
        ^ ((w >> 64) as u64).rotate_left(47)
        ^ u64::from(p.size())
        ^ if p.turn() == Player::Black {
            0
        } else {
            0x9e3779b97f4a7c15
        };
    h ^= h >> 30;
    h = h.wrapping_mul(0xbf58476d1ce4e5b9);
    h ^= h >> 27;
    (h as usize) % len
}

struct Search<'a, F> {
    nodes: u64,
    limit: u64,
    cancelled: F,
    table: &'a mut [Option<Entry>],
}

impl<F: FnMut() -> bool> Search<'_, F> {
    fn visit(&mut self) -> Result<(), ()> {
        if (self.limit != 0 && self.nodes >= self.limit) || (self.cancelled)() {
            return Err(());
        }
        self.nodes += 1;
        Ok(())
    }

    fn negamax(&mut self, p: Position, depth: u8, mut alpha: i32, beta: i32) -> Result<i32, ()> {
        self.visit()?;
        let mut moves = p.legal_moves();
        if moves == 0 {
            return if p.is_terminal() {
                Ok(terminal(p))
            } else {
                Ok(-self.negamax(p.pass().expect("forced pass"), depth, -beta, -alpha)?)
            };
        }
        if depth == 0 {
            return Ok(evaluate(p));
        }
        let alpha0 = alpha;
        let beta0 = beta;
        let index = if self.table.is_empty() {
            None
        } else {
            Some(slot(p, self.table.len()))
        };
        let mut preferred = None;
        if let Some(e) = index
            .and_then(|i| self.table[i])
            .filter(|e| e.position == p)
        {
            preferred = e.best;
            if e.depth == depth {
                match e.bound {
                    Bound::Exact => return Ok(e.score),
                    Bound::Lower if e.score >= beta => return Ok(e.score),
                    Bound::Upper if e.score <= alpha => return Ok(e.score),
                    _ => {}
                }
            }
        }
        let mut best = -INF;
        let mut best_move = None;
        while moves != 0 {
            let i = preferred
                .take()
                .filter(|i| moves & (1u128 << i) != 0)
                .unwrap_or_else(|| moves.trailing_zeros() as u8);
            moves &= !(1u128 << i);
            let child = p.play(i).expect("generated legal move");
            let value = -self.negamax(child, depth - 1, -beta, -alpha)?;
            if value > best {
                best = value;
                best_move = Some(i);
            }
            alpha = alpha.max(best);
            if alpha >= beta {
                break;
            }
        }
        if let Some(i) = index {
            let bound = if best <= alpha0 {
                Bound::Upper
            } else if best >= beta0 {
                Bound::Lower
            } else {
                Bound::Exact
            };
            self.table[i] = Some(Entry {
                position: p,
                depth,
                score: best,
                bound,
                best: best_move,
            });
        }
        Ok(best)
    }

    fn root(&mut self, p: Position, depth: u8) -> Result<(Option<u8>, i32), ()> {
        self.visit()?;
        let mut moves = p.legal_moves();
        if moves == 0 {
            if p.is_terminal() {
                return Ok((None, terminal(p)));
            }
            return Ok((
                None,
                -self.negamax(p.pass().expect("forced pass"), depth, -INF, INF)?,
            ));
        }
        let mut best = -INF;
        let mut chosen = None;
        // Stable tie breaking: visit squares in ascending index order.
        while moves != 0 {
            let i = moves.trailing_zeros() as u8;
            moves &= moves - 1;
            let value = -self.negamax(
                p.play(i).expect("generated legal move"),
                depth - 1,
                -INF,
                -best,
            )?;
            if value > best {
                best = value;
                chosen = Some(i);
            }
        }
        Ok((chosen, best))
    }
}

/// Iterative deepening. Incomplete iterations never replace a completed result.
/// A cancelled search still returns a legal fallback move, if one exists.
/// No allocation, clock, threads, or platform-specific services are required.
pub fn search<F: FnMut() -> bool>(
    p: Position,
    limits: Limits,
    table: &mut [Option<Entry>],
    cancelled: F,
) -> Outcome {
    table.fill(None);
    let moves = p.legal_moves();
    let mut result = Outcome {
        best: if moves == 0 {
            None
        } else {
            Some(moves.trailing_zeros() as u8)
        },
        score: evaluate(p),
        depth: 0,
        nodes: 0,
        exact: p.is_terminal(),
        interrupted: false,
    };
    if result.exact {
        return result;
    }
    let empties = p.empty_count() as u8;
    let depth = if empties <= limits.exact_empties {
        empties
    } else {
        limits.depth.min(empties)
    };
    let mut state = Search {
        nodes: 0,
        limit: limits.nodes,
        cancelled,
        table,
    };
    for d in 1..=depth {
        match state.root(p, d) {
            Ok((best, score)) => {
                result.best = best;
                result.score = score;
                result.depth = d;
                result.exact = d == empties;
            }
            Err(()) => {
                result.interrupted = true;
                break;
            }
        }
    }
    result.nodes = state.nodes;
    result
}

/// Decode an exact search score into its final disc difference.
pub fn exact_difference(result: Outcome) -> Option<i32> {
    if !result.exact {
        None
    } else {
        Some(result.score - result.score.signum() * WIN)
    }
}
