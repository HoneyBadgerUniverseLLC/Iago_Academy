//! Game session model.
//!
//! Everything the interface needs to know about a game lives here: the position,
//! the move history, whose turn is next and what the engine should do about it.
//! There is no egui, no thread and no file access in this module, so the rules
//! of the session can be tested on their own.
//!
//! The position is never stored alongside the history: it is replayed from the
//! start whenever the history changes. That keeps undo, redo and loading on one
//! code path, and it means every position the interface shows has already been
//! validated by the rules engine.

use iago_engine::book;
use iago_engine::levels::{Level, MAX_DIFFICULTY, get_level};
use iago_engine::search::{Entry, Limits, Outcome, Rng, random_move, search};
use iago_engine::{Player, Position};

/// Who controls each side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    HumanVsHuman,
    HumanVsAi,
    AiVsAi,
}

impl Mode {
    pub const ALL: [Mode; 3] = [Mode::HumanVsHuman, Mode::HumanVsAi, Mode::AiVsAi];

    pub const fn label(self) -> &'static str {
        match self {
            Mode::HumanVsHuman => "Two players",
            Mode::HumanVsAi => "Player vs computer",
            Mode::AiVsAi => "Computer vs computer",
        }
    }

    /// True when the engine controls *player*.
    pub fn is_engine(self, player: Player, human_side: Player) -> bool {
        match self {
            Mode::HumanVsHuman => false,
            Mode::HumanVsAi => player != human_side,
            Mode::AiVsAi => true,
        }
    }
}

/// One recorded ply. Forced passes are recorded so replay keeps the turn order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ply {
    pub player: Player,
    /// Square index, or `None` for a pass.
    pub index: Option<u8>,
}

/// What the interface should ask the engine for next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    /// A human may place a disc.
    Human,
    /// The side to move has no legal move and must pass.
    ForcedPass,
    /// The engine is to move.
    Engine,
    /// The game is over.
    Finished,
}

/// How the engine settled on a move, for the status line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Choice {
    Book {
        name: &'static str,
        index: u8,
    },
    Random {
        index: u8,
    },
    Search {
        index: u8,
        score: i32,
        depth: u8,
        nodes: u64,
        exact: bool,
        interrupted: bool,
        pv: Vec<u8>,
    },
    /// No legal move: the side to move must pass.
    Pass,
}

impl Choice {
    pub fn index(&self) -> Option<u8> {
        match self {
            Choice::Book { index, .. }
            | Choice::Random { index }
            | Choice::Search { index, .. } => Some(*index),
            Choice::Pass => None,
        }
    }

    /// Short human-readable summary.
    pub fn summary(&self) -> String {
        match self {
            Choice::Book { name, index } => format!("Opening book “{name}” plays square {index}."),
            Choice::Random { index } => format!("Random legal move: square {index}."),
            Choice::Search {
                index,
                score,
                depth,
                nodes,
                exact,
                interrupted,
                ..
            } => {
                let kind = if *exact {
                    "solved"
                } else if *interrupted {
                    "stopped"
                } else {
                    "searched"
                };
                format!("Square {index}: score {score}, depth {depth}, {nodes} nodes ({kind}).")
            }
            Choice::Pass => "No legal move: pass.".to_string(),
        }
    }
}

/// A complete game session.
#[derive(Clone, Debug)]
pub struct Game {
    size: u8,
    mode: Mode,
    human_side: Player,
    difficulty: u8,
    plies: Vec<Ply>,
    redo: Vec<Ply>,
    last_move: Option<u8>,
    seed: u64,
    /// Engine report for the last move, for the status line.
    pub last_choice: Option<Choice>,
}

impl Game {
    pub fn new(size: u8, mode: Mode, difficulty: u8) -> Self {
        Self {
            size,
            mode,
            human_side: Player::Black,
            difficulty: difficulty.clamp(1, MAX_DIFFICULTY),
            plies: Vec::new(),
            redo: Vec::new(),
            last_move: None,
            seed: 0x1A60_0000_0000_0001,
            last_choice: None,
        }
    }

    /// Rebuild a session from a recorded move list.
    ///
    /// Every ply is replayed and validated, so a truncated or corrupted save can
    /// never produce an illegal position. This is the entry point for loading
    /// saved games.
    pub fn with_plies(
        size: u8,
        mode: Mode,
        difficulty: u8,
        plies: &[Ply],
    ) -> Result<Self, &'static str> {
        let mut game = Self::new(size, mode, difficulty);
        for ply in plies {
            if game.turn() != ply.player {
                return Err("recorded move is out of turn");
            }
            match ply.index {
                Some(index) => game.play(index)?,
                None => game.pass()?,
            }
        }
        game.last_choice = None;
        Ok(game)
    }

    pub fn size(&self) -> u8 {
        self.size
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
    }

    pub fn human_side(&self) -> Player {
        self.human_side
    }

    pub fn set_human_side(&mut self, side: Player) {
        self.human_side = side;
    }

    pub fn difficulty(&self) -> u8 {
        self.difficulty
    }

    pub fn level(&self) -> &'static Level {
        get_level(self.difficulty)
    }

    pub fn set_difficulty(&mut self, difficulty: u8) {
        self.difficulty = difficulty.clamp(1, MAX_DIFFICULTY);
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Advance the seed so consecutive engine decisions differ.
    pub fn next_seed(&mut self) -> u64 {
        let mut rng = Rng::new(self.seed);
        self.seed = rng.next_u64();
        rng.next_u64()
    }

    /// Replay the history into a position.
    pub fn position(&self) -> Position {
        let mut position = Position::new(self.size).expect("valid board size");
        for ply in &self.plies {
            match ply.index {
                Some(index) => position = position.play(index).expect("recorded move is legal"),
                None => position = position.pass().expect("recorded pass is legal"),
            }
        }
        position
    }

    pub fn plies(&self) -> &[Ply] {
        &self.plies
    }

    /// Move indices only, for the opening book.
    pub fn move_indices(&self) -> Vec<u8> {
        self.plies.iter().filter_map(|ply| ply.index).collect()
    }

    pub fn last_move(&self) -> Option<u8> {
        self.last_move
    }

    pub fn legal_moves(&self) -> u128 {
        self.position().legal_moves()
    }

    pub fn is_legal(&self, index: u8) -> bool {
        self.legal_moves() & (1u128 << index) != 0
    }

    pub fn finished(&self) -> bool {
        self.position().is_terminal()
    }

    pub fn score(&self) -> (u32, u32) {
        self.position().score()
    }

    pub fn turn(&self) -> Player {
        self.position().turn()
    }

    /// True when the game is decided by the disc count.
    pub fn winner(&self) -> Option<Option<Player>> {
        if !self.finished() {
            return None;
        }
        let (black, white) = self.score();
        Some(match black.cmp(&white) {
            core::cmp::Ordering::Greater => Some(Player::Black),
            core::cmp::Ordering::Less => Some(Player::White),
            core::cmp::Ordering::Equal => None,
        })
    }

    /// What the interface should do now.
    pub fn next_turn(&self) -> Turn {
        let position = self.position();
        if position.is_terminal() {
            Turn::Finished
        } else if position.legal_moves() == 0 {
            Turn::ForcedPass
        } else if self.mode.is_engine(position.turn(), self.human_side) {
            Turn::Engine
        } else {
            Turn::Human
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.plies.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Play a square for the side to move.
    pub fn play(&mut self, index: u8) -> Result<(), &'static str> {
        let position = self.position();
        if position.is_terminal() {
            return Err("The game is already over.");
        }
        if position.legal_moves() == 0 {
            return Err("No legal move: pass instead.");
        }
        if !self.is_legal(index) {
            return Err("That square is not a legal move.");
        }
        self.redo.clear();
        self.plies.push(Ply {
            player: position.turn(),
            index: Some(index),
        });
        self.last_move = Some(index);
        Ok(())
    }

    /// Record the forced pass of the side to move.
    pub fn pass(&mut self) -> Result<(), &'static str> {
        let position = self.position();
        if position.is_terminal() {
            return Err("The game is already over.");
        }
        if position.legal_moves() != 0 {
            return Err("A move is available, so passing is not allowed.");
        }
        self.redo.clear();
        self.plies.push(Ply {
            player: position.turn(),
            index: None,
        });
        self.last_move = None;
        Ok(())
    }

    /// Undo back to the last position at which a human was to move.
    ///
    /// One ply in a two-player game; in a game against the computer the reply is
    /// removed as well, so undo always hands the board back to the player.
    pub fn undo(&mut self) -> bool {
        if self.plies.is_empty() {
            return false;
        }
        let mut removed = 0;
        while let Some(ply) = self.plies.pop() {
            self.redo.push(ply);
            removed += 1;
            let position = self.position();
            let human = !self.mode.is_engine(position.turn(), self.human_side)
                || self.mode == Mode::HumanVsHuman;
            if self.plies.is_empty() || human || position.is_terminal() {
                break;
            }
        }
        self.last_move = self.plies.iter().rev().find_map(|ply| ply.index);
        removed > 0
    }

    /// Replay one undone ply.
    pub fn redo(&mut self) -> bool {
        let Some(ply) = self.redo.pop() else {
            return false;
        };
        self.plies.push(ply);
        self.last_move = ply.index;
        true
    }

    /// The last forced pass, if the side to move must pass.
    pub fn must_pass(&self) -> bool {
        let position = self.position();
        !position.is_terminal() && position.legal_moves() == 0
    }

    /// Book name for the current move sequence.
    pub fn opening_name(&self) -> Option<&'static str> {
        book::name_for(self.size, &self.move_indices())
    }

    /// Limits for the engine at the active difficulty.
    pub fn limits(&self, seed: u64) -> Limits {
        self.level().limits(seed)
    }

    /// Decide the engine's move without any threading.
    ///
    /// Used by the interface through the worker and directly by the tests. The
    /// `table` and `pv` buffers are caller-owned, as in the engine.
    pub fn choose(&mut self, table: &mut [Option<Entry>], pv: &mut [u8], seed: u64) -> Choice {
        let position = self.position();
        if position.is_terminal() {
            return Choice::Pass;
        }
        let moves = position.legal_moves();
        if moves == 0 {
            return Choice::Pass;
        }
        let level = self.level();
        if level.random_move_percent >= 100 {
            let index = random_move(position, seed).expect("legal move exists");
            return Choice::Random { index };
        }
        let history = self.move_indices();
        if level.use_book
            && let Some(index) = book::lookup(self.size, &history)
            && moves & (1u128 << index) != 0
        {
            let name = book::name_for(self.size, &history).unwrap_or("Opening book");
            return Choice::Book { index, name };
        }
        let out: Outcome = search(position, level.limits(seed), table, pv, || false);
        let index = out.best.unwrap_or_else(|| moves.trailing_zeros() as u8);
        Choice::Search {
            index,
            score: out.score,
            depth: out.depth,
            nodes: out.nodes,
            exact: out.exact,
            interrupted: out.interrupted,
            pv: pv[..out.pv_len].to_vec(),
        }
    }
}
