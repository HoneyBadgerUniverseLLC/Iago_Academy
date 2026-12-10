//! Saving and loading a game.
//!
//! The file is small, versioned and line oriented, so a person can read it and
//! a damaged file can be rejected before it reaches the rules engine:
//!
//! ```text
//! iago-academy-game 1
//! board 8
//! mode player-vs-computer
//! difficulty 3
//! human black
//! moves d3 c5 pass f6
//! ```
//!
//! The reader never trusts the file. It bounds the size, requires the format
//! line, rejects unknown keys, and finally rebuilds the game through
//! [`Game::with_plies`], which replays every move against the rules. A file that
//! survives is a legal game by construction. Writing goes through a temporary
//! file and a rename, so an interrupted save cannot destroy the previous one.

use std::fmt;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use iago_engine::levels::MAX_DIFFICULTY;
use iago_engine::{Player, Position};

use crate::notation::{parse_square, square_name};
use crate::session::{Game, Mode, Ply};

/// First line of every file.
pub const MAGIC: &str = "iago-academy-game";
/// Current format version.
pub const FORMAT_VERSION: u32 = 1;
/// Hard limit on the size of a save file.
pub const MAX_BYTES: u64 = 64 * 1024;
/// Hard limit on the number of recorded plies (a 10×10 game cannot exceed 100
/// placements, so this leaves generous room for recorded passes).
pub const MAX_PLIES: usize = 400;
/// Environment variable that overrides where saves live, for tests and for a
/// maintainer running several profiles side by side.
pub const DATA_DIR_ENV: &str = "IAGO_DATA_DIR";
const SAVE_FILE: &str = "current-game.iago.txt";

/// A validated save file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedGame {
    pub size: u8,
    pub mode: Mode,
    pub difficulty: u8,
    pub human_side: Player,
    pub plies: Vec<Ply>,
}

impl SavedGame {
    /// Snapshot of a live game.
    pub fn of(game: &Game) -> Self {
        Self {
            size: game.size(),
            mode: game.mode(),
            difficulty: game.difficulty(),
            human_side: game.human_side(),
            plies: game.plies().to_vec(),
        }
    }

    /// Rebuild a playable session, validating every recorded ply.
    pub fn into_game(self) -> Result<Game, LoadError> {
        let mut game = Game::with_plies(self.size, self.mode, self.difficulty, &self.plies)
            .map_err(LoadError::Illegal)?;
        game.set_human_side(self.human_side);
        Ok(game)
    }
}

/// Why a save file was refused.
#[derive(Debug)]
pub enum LoadError {
    /// The file could not be read.
    Io(io::Error),
    /// The file is larger than [`MAX_BYTES`].
    TooLarge,
    /// The first line is missing or names a different format or version.
    NotASaveFile,
    /// A line could not be understood.
    Malformed(String),
    /// The recorded moves are not a legal game.
    Illegal(&'static str),
    /// Too many plies were recorded.
    TooManyPlies,
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::Io(error) => write!(f, "could not read the save file: {error}"),
            LoadError::TooLarge => write!(f, "the save file is too large"),
            LoadError::NotASaveFile => write!(f, "this is not an Iago Academy save file"),
            LoadError::Malformed(line) => write!(f, "unreadable line: {line}"),
            LoadError::Illegal(reason) => write!(f, "the saved game is not legal: {reason}"),
            LoadError::TooManyPlies => write!(f, "the save file records too many moves"),
        }
    }
}

impl std::error::Error for LoadError {}

/// Settings that do not follow the move list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub size: u8,
    pub mode: Mode,
    pub difficulty: u8,
    pub human_side: Player,
}

impl Settings {
    pub fn of(game: &Game) -> Self {
        Self {
            size: game.size(),
            mode: game.mode(),
            difficulty: game.difficulty(),
            human_side: game.human_side(),
        }
    }
}

fn mode_name(mode: Mode) -> &'static str {
    match mode {
        Mode::HumanVsHuman => "two-players",
        Mode::HumanVsAi => "player-vs-computer",
        Mode::AiVsAi => "computer-vs-computer",
    }
}

fn parse_mode(text: &str) -> Option<Mode> {
    match text {
        "two-players" => Some(Mode::HumanVsHuman),
        "player-vs-computer" => Some(Mode::HumanVsAi),
        "computer-vs-computer" => Some(Mode::AiVsAi),
        _ => None,
    }
}

fn side_name(side: Player) -> &'static str {
    match side {
        Player::Black => "black",
        Player::White => "white",
    }
}

fn parse_side(text: &str) -> Option<Player> {
    match text {
        "black" => Some(Player::Black),
        "white" => Some(Player::White),
        _ => None,
    }
}

/// Render a game as the text form.
pub fn encode(game: &Game) -> String {
    let mut out = String::new();
    out.push_str(&format!("{MAGIC} {FORMAT_VERSION}\n"));
    out.push_str(&format!("board {}\n", game.size()));
    out.push_str(&format!("mode {}\n", mode_name(game.mode())));
    out.push_str(&format!("difficulty {}\n", game.difficulty()));
    out.push_str(&format!("human {}\n", side_name(game.human_side())));
    out.push_str("moves");
    for ply in game.plies() {
        match ply.index {
            Some(index) => {
                out.push(' ');
                out.push_str(&square_name(game.size(), index));
            }
            None => out.push_str(" pass"),
        }
    }
    out.push('\n');
    out
}

/// Parse the text form. Every recorded move is validated against the rules.
pub fn decode(text: &str) -> Result<SavedGame, LoadError> {
    let mut lines = text.lines();
    let header = lines.next().unwrap_or_default().trim();
    let mut header_parts = header.split_whitespace();
    if header_parts.next() != Some(MAGIC) {
        return Err(LoadError::NotASaveFile);
    }
    match header_parts.next().and_then(|v| v.parse::<u32>().ok()) {
        Some(FORMAT_VERSION) => {}
        _ => return Err(LoadError::NotASaveFile),
    }

    let mut size: Option<u8> = None;
    let mut mode: Option<Mode> = None;
    let mut difficulty: Option<u8> = None;
    let mut human: Option<Player> = None;
    let mut plies: Option<Vec<Ply>> = None;

    for raw in lines {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        let (key, value) = match line.split_once(' ') {
            Some((key, value)) => (key, value.trim()),
            None => (line, ""),
        };
        let duplicate = LoadError::Malformed(line.to_string());
        match key {
            "board" => {
                if size.is_some() {
                    return Err(duplicate);
                }
                let parsed: u8 = value
                    .parse()
                    .map_err(|_| LoadError::Malformed(line.to_string()))?;
                if !matches!(parsed, 6 | 8 | 10) {
                    return Err(LoadError::Malformed(line.to_string()));
                }
                size = Some(parsed);
            }
            "mode" => {
                if mode.is_some() {
                    return Err(duplicate);
                }
                mode = Some(parse_mode(value).ok_or(LoadError::Malformed(line.to_string()))?);
            }
            "difficulty" => {
                if difficulty.is_some() {
                    return Err(duplicate);
                }
                let parsed: u8 = value
                    .parse()
                    .map_err(|_| LoadError::Malformed(line.to_string()))?;
                if !(1..=MAX_DIFFICULTY).contains(&parsed) {
                    return Err(LoadError::Malformed(line.to_string()));
                }
                difficulty = Some(parsed);
            }
            "human" => {
                if human.is_some() {
                    return Err(duplicate);
                }
                human = Some(parse_side(value).ok_or(LoadError::Malformed(line.to_string()))?);
            }
            "moves" => {
                if plies.is_some() {
                    return Err(duplicate);
                }
                let board = size.ok_or_else(|| {
                    LoadError::Malformed("moves recorded before the board size".to_string())
                })?;
                let mut recorded = Vec::new();
                for token in value.split_whitespace() {
                    if token == "pass" {
                        recorded.push(Ply {
                            player: Player::Black,
                            index: None,
                        });
                    } else {
                        let index = parse_square(board, token)
                            .ok_or_else(|| LoadError::Malformed(token.to_string()))?;
                        recorded.push(Ply {
                            player: Player::Black,
                            index: Some(index),
                        });
                    }
                    if recorded.len() > MAX_PLIES {
                        return Err(LoadError::TooManyPlies);
                    }
                }
                plies = Some(recorded);
            }
            _ => return Err(LoadError::Malformed(line.to_string())),
        }
    }

    let size = size.ok_or_else(|| LoadError::Malformed("no board size".to_string()))?;
    let mode = mode.ok_or_else(|| LoadError::Malformed("no game mode".to_string()))?;
    let difficulty = difficulty.ok_or_else(|| LoadError::Malformed("no difficulty".to_string()))?;
    let human = human.ok_or_else(|| LoadError::Malformed("no human side".to_string()))?;
    let plies = plies.ok_or_else(|| LoadError::Malformed("no move list".to_string()))?;

    // Replay the recorded moves against the rules; the players are implied by
    // the position, so any mismatch is caught here.
    let mut position = Position::new(size).expect("validated board size");
    let mut ordered = Vec::with_capacity(plies.len());
    for ply in plies {
        let player = position.turn();
        match ply.index {
            Some(index) => {
                if position.legal_moves() & (1u128 << index) == 0 {
                    return Err(LoadError::Illegal("a recorded move is not legal"));
                }
                position = position
                    .play(index)
                    .map_err(|_| LoadError::Illegal("a recorded move is not legal"))?;
            }
            None => {
                position = position
                    .pass()
                    .map_err(|_| LoadError::Illegal("a recorded pass is not legal"))?;
            }
        }
        ordered.push(Ply {
            player,
            index: ply.index,
        });
    }

    Ok(SavedGame {
        size,
        mode,
        difficulty,
        human_side: human,
        plies: ordered,
    })
}

/// Where saves live.
///
/// `IAGO_DATA_DIR` wins when it is set, which keeps tests and parallel profiles
/// out of the user's real data directory.
pub fn data_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os(DATA_DIR_ENV) {
        return Some(PathBuf::from(dir));
    }
    let home = std::env::var_os("HOME").map(PathBuf::from)?;
    if cfg!(target_os = "macos") {
        Some(home.join("Library/Application Support/Iago Academy"))
    } else if cfg!(target_os = "windows") {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .map(|dir| dir.join("Iago Academy"))
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .map(|dir| dir.join("iago-academy"))
            .or_else(|| Some(home.join(".local/share/iago-academy")))
    }
}

/// Persistent display and accessibility preferences, independent of a game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ViewSettings {
    pub high_contrast: bool,
    pub reduced_motion: bool,
    pub show_coordinates: bool,
}

impl Default for ViewSettings {
    fn default() -> Self {
        Self { high_contrast: false, reduced_motion: false, show_coordinates: true }
    }
}

impl ViewSettings {
    pub fn load(path: &Path) -> io::Result<Self> {
        let mut text = String::new();
        fs::File::open(path)?.take(129).read_to_string(&mut text)?;
        let mut lines = text.lines();
        let invalid = || io::Error::new(io::ErrorKind::InvalidData, "invalid view settings");
        if text.len() > 128 || lines.next() != Some("iago-view 1") {
            return Err(invalid());
        }
        fn flag(line: Option<&str>, name: &str) -> Option<bool> {
            let (key, value) = line?.split_once(' ')?;
            if key != name { return None; }
            match value { "true" => Some(true), "false" => Some(false), _ => None }
        }
        let result = Self {
            high_contrast: flag(lines.next(), "high-contrast").ok_or_else(invalid)?,
            reduced_motion: flag(lines.next(), "reduced-motion").ok_or_else(invalid)?,
            show_coordinates: flag(lines.next(), "coordinates").ok_or_else(invalid)?,
        };
        if lines.next().is_some() { return Err(invalid()); }
        Ok(result)
    }

    pub fn save(self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let temporary = path.with_extension("tmp");
        let content = format!(
            "iago-view 1\nhigh-contrast {}\nreduced-motion {}\ncoordinates {}\n",
            self.high_contrast, self.reduced_motion, self.show_coordinates
        );
        fs::write(&temporary, content)?;
        fs::rename(&temporary, path)
    }
}

pub fn view_settings_path() -> Option<PathBuf> {
    data_dir().map(|dir| dir.join("view-settings.txt"))
}

/// Full path of the autosave file.
pub fn save_path() -> Option<PathBuf> {
    data_dir().map(|dir| dir.join(SAVE_FILE))
}

/// Write a game atomically: a temporary sibling is written, flushed, then
/// renamed over the previous file.
pub fn save_to(path: &Path, game: &Game) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let temporary = path.with_extension("tmp");
    fs::write(&temporary, encode(game))?;
    fs::rename(&temporary, path)
}

/// Save to the autosave location, if one can be determined.
pub fn autosave(game: &Game) -> io::Result<PathBuf> {
    let path = save_path().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            "no user data directory could be determined",
        )
    })?;
    save_to(&path, game)?;
    Ok(path)
}

/// Read and validate a save file, refusing anything oversized.
pub fn load_from(path: &Path) -> Result<SavedGame, LoadError> {
    let file = fs::File::open(path).map_err(LoadError::Io)?;
    let mut text = String::new();
    file.take(MAX_BYTES + 1)
        .read_to_string(&mut text)
        .map_err(LoadError::Io)?;
    if text.len() as u64 > MAX_BYTES {
        return Err(LoadError::TooLarge);
    }
    decode(&text)
}

/// Load the autosave file, if there is one.
pub fn load_autosave() -> Option<Result<SavedGame, LoadError>> {
    let path = save_path()?;
    if !path.exists() {
        return None;
    }
    Some(load_from(&path))
}
