//! Allocation-free, deterministic alpha-beta search.
//!
//! The caller supplies the transposition table, the principal-variation buffer
//! and a cancellation callback; the engine itself needs no clock, threads,
//! allocator or platform services. Everything is integer arithmetic, so a
//! search is reproducible from its inputs and its seed.
//!
//! Features, following the Python v4.0.1 reference:
//!
//! * principal-variation search with a null-window re-search;
//! * a depth-preferred transposition table that stores the whole position, so a
//!   hash collision can only cost a table entry, never a wrong score;
//! * iterative deepening with aspiration windows;
//! * move ordering by transposition-table move, killer moves, history and the
//!   static square table;
//! * in-tree exact endgame extensions, and one final full solve at the root
//!   once the empty count drops to [`Limits::exact_empties`];
//! * a bounded principal variation, extracted from the table after each
//!   completed iteration;
//! * optional seeded score noise, so weaker presets can be fallible while
//!   staying reproducible.

use crate::eval::{self, TERMINAL_BONUS};
use crate::Position;

/// Score larger than any static evaluation but small enough to negate safely.
pub const INF: i32 = 1 << 30;

/// A score at or beyond this magnitude means the endgame was solved.
pub const WIN_THRESHOLD: i32 = 10_000_000;

/// In-tree endgame extensions stay shallow enough that one iteration can always
/// finish; deep solves happen at the root.
const IN_TREE_EXACT: u8 = 6;

const NO_MOVE: u8 = u8::MAX;
const MAX_SQUARES: usize = 100;
const MAX_PLY: usize = 102;

/// Constraints for one search.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Maximum normal placement depth. Exact endgame work may extend it.
    pub depth: u8,
    /// Maximum visited nodes. Zero means no node limit.
    pub nodes: u64,
    /// Attempt an exact solve when at most this many squares remain.
    pub exact_empties: u8,
    /// Random score noise, added per root move for weaker presets.
    pub noise: i32,
    /// Seed for the noise generator, so a noisy search repeats exactly.
    pub seed: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            depth: 8,
            nodes: 0,
            exact_empties: 0,
            noise: 0,
            seed: 0,
        }
    }
}

/// Outcome of a search.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outcome {
    /// Best move index, or `None` when the side to move must pass.
    pub best: Option<u8>,
    /// Score from the side to move's perspective.
    pub score: i32,
    /// Completed iteration depth.
    pub depth: u8,
    /// Nodes visited.
    pub nodes: u64,
    /// True when the endgame was solved exactly.
    pub exact: bool,
    /// True when a node budget or the cancellation callback stopped the search.
    pub interrupted: bool,
    /// Number of moves written to the caller's principal-variation buffer.
    pub pv_len: usize,
}

impl Outcome {
    /// Exact final disc difference, when the endgame was solved.
    pub fn exact_difference(&self) -> Option<i32> {
        if !self.exact {
            return None;
        }
        let score = self.score;
        let bonus = match score.cmp(&0) {
            core::cmp::Ordering::Greater => TERMINAL_BONUS,
            core::cmp::Ordering::Less => -TERMINAL_BONUS,
            core::cmp::Ordering::Equal => 0,
        };
        Some((score - bonus) / 1000)
    }
}

/// Decode an exact search score into its final disc difference.
pub fn exact_difference(result: Outcome) -> Option<i32> {
    result.exact_difference()
}

/// Small deterministic generator, so noisy play is reproducible from a seed.
#[derive(Clone, Copy, Debug)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// SplitMix64 next value.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform value in `0..bound`; `bound` must be non-zero.
    pub fn below(&mut self, bound: u32) -> u32 {
        if bound <= 1 {
            return 0;
        }
        (self.next_u64() % u64::from(bound)) as u32
    }
}

/// Index of the *n*-th set bit (zero based) in *mask*.
pub fn nth_set_bit(mask: u128, n: u32) -> Option<u8> {
    let mut rest = mask;
    for _ in 0..n {
        if rest == 0 {
            return None;
        }
        rest &= rest - 1;
    }
    if rest == 0 {
        None
    } else {
        Some(rest.trailing_zeros() as u8)
    }
}

/// Uniformly random legal move, reproducible from *seed*.
pub fn random_move(p: Position, seed: u64) -> Option<u8> {
    let moves = p.legal_moves();
    let count = moves.count_ones();
    if count == 0 {
        return None;
    }
    let mut rng = Rng::new(seed);
    nth_set_bit(moves, rng.below(count))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Bound {
    Exact,
    Lower,
    Upper,
}

/// One transposition-table slot. The full position is stored so a collision
/// cannot produce a false hit.
#[derive(Clone, Copy, Debug)]
pub struct Entry {
    position: Position,
    depth: u8,
    score: i32,
    bound: Bound,
    best: u8,
}

/// Static move-ordering values for every square on a *size* board.
///
/// Corners are best, X-squares worst, edges good and squares next to a corner
/// on an edge slightly bad — the ordering the Python edition uses.
pub fn square_priority(size: u8) -> [i32; MAX_SQUARES] {
    let n = i32::from(size);
    let mut table = [0i32; MAX_SQUARES];
    for row in 0..n {
        for col in 0..n {
            let edge_row = row == 0 || row == n - 1;
            let edge_col = col == 0 || col == n - 1;
            let value = if edge_row && edge_col {
                4000
            } else if (row == 1 || row == n - 2) && (col == 1 || col == n - 2) {
                -1200
            } else if edge_row || edge_col {
                // The two edge squares next to a corner, exactly as the
                // Python reference defines them (not every inner edge square).
                let near_corner = (edge_row && (col == 1 || col == n - 2))
                    || (edge_col && (row == 1 || row == n - 2));
                if near_corner {
                    -300
                } else {
                    320
                }
            } else {
                // Python: 60 - int(distance * 8) around a half-square centre;
                // scaled by two so the arithmetic stays integral.
                60 - 4 * ((2 * row - n + 1).abs() + (2 * col - n + 1).abs())
            };
            table[(row * n + col) as usize] = value;
        }
    }
    table
}

fn slot(position: Position, len: usize) -> usize {
    let (b, w) = position.bits();
    let mut h = (b as u64)
        ^ ((b >> 64) as u64).rotate_left(13)
        ^ (w as u64).rotate_left(29)
        ^ ((w >> 64) as u64).rotate_left(47)
        ^ u64::from(position.size())
        ^ if position.turn() == crate::Player::Black {
            0
        } else {
            0x9E37_79B9_7F4A_7C15
        };
    h ^= h >> 30;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 27;
    (h as usize) % len
}

struct Searcher<'a, F> {
    nodes: u64,
    limit: u64,
    cancelled: F,
    table: &'a mut [Option<Entry>],
    priority: [i32; MAX_SQUARES],
    history: [i32; MAX_SQUARES],
    killers: [[u8; 2]; MAX_PLY],
    exact_mode: bool,
    extend_empties: u8,
    noise: i32,
    rng: Rng,
    partial_index: u8,
    partial_score: i32,
    /// Best move from the previous iteration, tried first at the root.
    root_hint: u8,
    pv: &'a mut [u8],
}

impl<F: FnMut() -> bool> Searcher<'_, F> {
    fn visit(&mut self) -> Result<(), ()> {
        if (self.limit != 0 && self.nodes >= self.limit) || (self.cancelled)() {
            return Err(());
        }
        self.nodes += 1;
        Ok(())
    }

    fn noise_value(&mut self) -> i32 {
        if self.noise <= 0 {
            return 0;
        }
        let span = (self.noise * 2 + 1) as u32;
        self.rng.below(span) as i32 - self.noise
    }

    fn killer_bonus(&self, index: u8, ply: u8) -> i32 {
        let Some(entry) = self.killers.get(ply as usize) else {
            return 0;
        };
        if index == entry[0] {
            6000
        } else if index == entry[1] {
            4000
        } else {
            0
        }
    }

    /// Pick the next move from *moves*: the table move first, then the best
    /// remaining by history, killers and the static square table. Equal values
    /// choose the higher index, matching the reference's descending sort.
    fn next_move(&mut self, moves: &mut u128, tt_move: u8, ply: u8) -> u8 {
        if tt_move != NO_MOVE && *moves & (1u128 << tt_move) != 0 {
            *moves &= !(1u128 << tt_move);
            return tt_move;
        }
        let mut best = NO_MOVE;
        let mut best_value = i32::MIN;
        let mut rest = *moves;
        while rest != 0 {
            let index = rest.trailing_zeros() as usize;
            rest &= rest - 1;
            let value =
                self.priority[index] + self.history[index] + self.killer_bonus(index as u8, ply);
            if value > best_value || (value == best_value && index as u8 > best) {
                best_value = value;
                best = index as u8;
            }
        }
        *moves &= !(1u128 << best);
        best
    }

    /// Root ordering uses the previous iteration's move and then only the
    /// static square table, so the chosen move for equally scored candidates
    /// never depends on the transposition table.
    fn next_root_move(&mut self, moves: &mut u128, hint: u8) -> u8 {
        if hint != NO_MOVE && *moves & (1u128 << hint) != 0 {
            *moves &= !(1u128 << hint);
            return hint;
        }
        let mut best = NO_MOVE;
        let mut best_value = i32::MIN;
        let mut rest = *moves;
        while rest != 0 {
            let index = rest.trailing_zeros() as usize;
            rest &= rest - 1;
            let value = self.priority[index];
            if value > best_value || (value == best_value && index as u8 > best) {
                best_value = value;
                best = index as u8;
            }
        }
        *moves &= !(1u128 << best);
        best
    }

    fn store(&mut self, p: Position, depth: u8, score: i32, bound: Bound, best: u8) {
        if self.table.is_empty() {
            return;
        }
        let index = slot(p, self.table.len());
        if let Some(existing) = self.table[index] {
            if existing.position == p && existing.depth > depth {
                return;
            }
        }
        self.table[index] = Some(Entry {
            position: p,
            depth,
            score,
            bound,
            best,
        });
    }

    fn record_cutoff(&mut self, index: u8, ply: u8, depth: u8) {
        if let Some(entry) = self.killers.get_mut(ply as usize) {
            if index != entry[0] {
                entry[1] = entry[0];
                entry[0] = index;
            }
        }
        if let Some(history) = self.history.get_mut(index as usize) {
            *history += i32::from(depth) * i32::from(depth);
        }
    }

    fn negamax(
        &mut self,
        p: Position,
        mut depth: u8,
        mut alpha: i32,
        mut beta: i32,
        ply: u8,
    ) -> Result<i32, ()> {
        self.visit()?;

        let mut tt_move = NO_MOVE;
        if !self.table.is_empty() {
            let index = slot(p, self.table.len());
            if let Some(entry) = self.table[index] {
                if entry.position == p {
                    tt_move = entry.best;
                    if entry.depth >= depth {
                        match entry.bound {
                            Bound::Exact => return Ok(entry.score),
                            Bound::Lower => alpha = alpha.max(entry.score),
                            Bound::Upper => beta = beta.min(entry.score),
                        }
                        if alpha >= beta {
                            return Ok(entry.score);
                        }
                    }
                }
            }
        }

        let mut moves = p.legal_moves();
        if moves == 0 {
            if p.with_turn(p.turn().opponent()).legal_moves() == 0 {
                let (own, other) = p.sides();
                return Ok(eval::terminal_score(own.count_ones(), other.count_ones()));
            }
            let passed = p.pass().expect("forced pass");
            return Ok(-self.negamax(passed, depth, -beta, -alpha, ply)?);
        }

        let empties = p.empty_count() as u8;
        if depth == 0 {
            if self.exact_mode || empties <= self.extend_empties {
                depth = empties;
            } else {
                return Ok(eval::evaluate_with_moves(p, moves));
            }
        }

        let alpha_original = alpha;
        let beta_original = beta;
        let mut best_score = -INF;
        let mut best_index = NO_MOVE;
        let mut first = true;
        while moves != 0 {
            let index = self.next_move(&mut moves, tt_move, ply);
            tt_move = NO_MOVE;
            let child = p.play(index).expect("generated legal move");
            let score = if first {
                first = false;
                -self.negamax(child, depth - 1, -beta, -alpha, ply + 1)?
            } else {
                let scout = -self.negamax(child, depth - 1, -alpha - 1, -alpha, ply + 1)?;
                if alpha < scout && scout < beta {
                    -self.negamax(child, depth - 1, -beta, -alpha, ply + 1)?
                } else {
                    scout
                }
            };
            if score > best_score {
                best_score = score;
                best_index = index;
            }
            alpha = alpha.max(score);
            if alpha >= beta {
                self.record_cutoff(index, ply, depth);
                break;
            }
        }

        let bound = if best_score <= alpha_original {
            Bound::Upper
        } else if best_score >= beta_original {
            Bound::Lower
        } else {
            Bound::Exact
        };
        self.store(p, depth, best_score, bound, best_index);
        Ok(best_score)
    }

    fn root(&mut self, p: Position, depth: u8, mut alpha: i32, beta: i32) -> Result<(u8, i32), ()> {
        let hint = core::mem::take(&mut self.root_hint);
        let mut moves = p.legal_moves();
        let alpha_original = alpha;
        let mut best_score = -INF;
        let mut best_index = NO_MOVE;
        let mut first = true;
        while moves != 0 {
            if (self.cancelled)() || (self.limit != 0 && self.nodes >= self.limit) {
                return Err(());
            }
            let index = self.next_root_move(&mut moves, hint);
            let child = p.play(index).expect("generated legal move");
            let mut score = if first {
                first = false;
                -self.negamax(child, depth - 1, -beta, -alpha, 1)?
            } else {
                let scout = -self.negamax(child, depth - 1, -alpha - 1, -alpha, 1)?;
                if alpha < scout && scout < beta {
                    -self.negamax(child, depth - 1, -beta, -alpha, 1)?
                } else {
                    scout
                }
            };
            // Noise makes a weak preset fallible; it must never disturb a solved
            // score, or the decoded disc difference would stop being exact.
            // (The Python edition does add noise here; this is a deliberate,
            // documented difference, and it only shows in solved endgames.)
            if !self.exact_mode && score.abs() < WIN_THRESHOLD {
                score += self.noise_value();
            }
            if score > best_score {
                best_score = score;
                best_index = index;
                if score > self.partial_score {
                    self.partial_score = score;
                    self.partial_index = index;
                }
            }
            alpha = alpha.max(score);
            if alpha >= beta {
                break;
            }
        }

        let bound = if best_score <= alpha_original {
            Bound::Upper
        } else if best_score >= beta {
            Bound::Lower
        } else {
            Bound::Exact
        };
        self.store(p, depth, best_score, bound, best_index);
        Ok((best_index, best_score))
    }

    /// Search *p* to *depth* with an aspiration window around *previous*.
    fn aspiration(
        &mut self,
        p: Position,
        depth: u8,
        previous: Option<i32>,
    ) -> Result<(u8, i32), ()> {
        let (mut alpha, mut beta) = (-INF, INF);
        if let Some(score) = previous {
            if depth >= 4 {
                alpha = score - 60;
                beta = score + 60;
            }
        }
        loop {
            let (index, score) = self.root(p, depth, alpha, beta)?;
            if score <= alpha && alpha > -INF {
                alpha = -INF;
                continue;
            }
            if score >= beta && beta < INF {
                beta = INF;
                continue;
            }
            return Ok((index, score));
        }
    }

    fn extract_pv(&mut self, root: Position, depth: u8) -> usize {
        let mut len = 0;
        if self.pv.is_empty() || self.table.is_empty() {
            return len;
        }
        let capacity = self.pv.len();
        let table: &[Option<Entry>] = self.table;
        let mut current = root;
        for _ in 0..depth {
            if len >= capacity {
                break;
            }
            let Some(entry) = table[slot(current, table.len())] else {
                break;
            };
            if entry.position != current || entry.best == NO_MOVE {
                break;
            }
            if current.legal_moves() & (1u128 << entry.best) == 0 {
                break;
            }
            self.pv[len] = entry.best;
            len += 1;
            let Ok(next) = current.play(entry.best) else {
                break;
            };
            current = if next.legal_moves() == 0 && !next.is_terminal() {
                match next.pass() {
                    Ok(passed) => passed,
                    Err(_) => break,
                }
            } else {
                next
            };
        }
        len
    }
}

/// Search *p* and return the best move, score, statistics and principal
/// variation.
///
/// * `table` is the caller's transposition storage; an empty slice disables it.
/// * `pv` receives the principal variation of the last completed iteration; an
///   empty slice disables it.
/// * `cancelled` is polled on every node and must be cheap.
pub fn search<F: FnMut() -> bool>(
    p: Position,
    limits: Limits,
    table: &mut [Option<Entry>],
    pv: &mut [u8],
    cancelled: F,
) -> Outcome {
    table.fill(None);

    let moves = p.legal_moves();
    let mut outcome = Outcome {
        best: if moves == 0 {
            None
        } else {
            Some(moves.trailing_zeros() as u8)
        },
        score: eval::evaluate(p),
        depth: 0,
        nodes: 0,
        exact: false,
        interrupted: false,
        pv_len: 0,
    };
    if p.is_terminal() {
        let (own, other) = p.sides();
        outcome.score = eval::terminal_score(own.count_ones(), other.count_ones());
        outcome.exact = true;
        outcome.best = None;
        return outcome;
    }

    let mut searcher = Searcher {
        nodes: 0,
        limit: limits.nodes,
        cancelled,
        table,
        priority: square_priority(p.size()),
        history: [0; MAX_SQUARES],
        killers: [[NO_MOVE; 2]; MAX_PLY],
        exact_mode: false,
        extend_empties: limits.exact_empties.min(IN_TREE_EXACT),
        noise: limits.noise.max(0),
        rng: Rng::new(limits.seed),
        partial_index: NO_MOVE,
        partial_score: -INF,
        root_hint: NO_MOVE,
        pv,
    };

    let empties = p.empty_count() as u8;
    if moves == 0 {
        // The side to move must pass; report the score after the pass but no
        // move, because playing is not possible.
        let exact = limits.exact_empties >= empties;
        searcher.exact_mode = exact;
        let depth = if exact {
            empties
        } else {
            limits.depth.min(empties)
        };
        let passed = p.pass().expect("forced pass");
        match searcher.aspiration(passed, depth.max(1), None) {
            Ok((_, score)) => {
                outcome.score = -score;
                outcome.depth = depth;
                outcome.exact = exact;
            }
            Err(()) => outcome.interrupted = true,
        }
        outcome.nodes = searcher.nodes;
        return outcome;
    }

    let max_depth = limits.depth.clamp(1, empties.max(1));
    let mut previous = None;
    for depth in 1..=max_depth {
        match searcher.aspiration(p, depth, previous) {
            Ok((index, score)) => {
                outcome.best = Some(index);
                outcome.score = score;
                outcome.depth = depth;
                outcome.exact = depth == empties;
                previous = Some(score);
                searcher.root_hint = index;
                outcome.pv_len = searcher.extract_pv(p, depth);
                if score.abs() >= WIN_THRESHOLD {
                    break;
                }
            }
            Err(()) => {
                outcome.interrupted = true;
                if outcome.depth == 0 && searcher.partial_index != NO_MOVE {
                    outcome.best = Some(searcher.partial_index);
                    outcome.score = searcher.partial_score;
                    outcome.depth = 1;
                }
                break;
            }
        }
    }

    if !outcome.interrupted && empties <= limits.exact_empties {
        searcher.exact_mode = true;
        let solve = searcher.aspiration(p, empties + 1, None);
        searcher.exact_mode = false;
        match solve {
            Ok((index, score)) => {
                outcome.best = Some(index);
                outcome.score = score;
                outcome.depth = empties;
                outcome.exact = true;
                outcome.pv_len = searcher.extract_pv(p, empties);
            }
            Err(()) => outcome.interrupted = true,
        }
    }

    outcome.nodes = searcher.nodes;
    outcome
}
