//! Save-file format: round trips, bounds and rejection of damaged input.

use std::fs;
use std::path::PathBuf;

use iago_desktop::persist::{
    self, LoadError, MAX_BYTES, SavedGame, decode, encode, load_from, save_to,
};
use iago_desktop::session::{Game, Mode, Ply};
use iago_engine::Player;

fn random_game(size: u8, mode: Mode, difficulty: u8, seed: u64) -> Game {
    let mut game = Game::new(size, mode, difficulty);
    let mut state = seed | 1;
    while !game.finished() {
        let moves = game.legal_moves();
        if moves == 0 {
            game.pass().unwrap();
            continue;
        }
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let mut rest = moves;
        for _ in 0..(state % u64::from(moves.count_ones())) {
            rest &= rest - 1;
        }
        game.play(rest.trailing_zeros() as u8).unwrap();
    }
    game
}

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "iago-persist-{}-{tag}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn a_game_survives_the_round_trip() {
    let mut game = Game::new(8, Mode::HumanVsAi, 4);
    game.set_human_side(Player::White);
    for _ in 0..4 {
        let index = game.legal_moves().trailing_zeros() as u8;
        game.play(index).unwrap();
    }
    let text = encode(&game);
    assert!(text.starts_with("iago-academy-game 1\n"));
    let saved = decode(&text).expect("a well-formed save");
    assert_eq!(saved.size, 8);
    assert_eq!(saved.mode, Mode::HumanVsAi);
    assert_eq!(saved.difficulty, 4);
    assert_eq!(saved.human_side, Player::White);
    assert_eq!(saved.plies.len(), 4);

    let restored = saved.into_game().expect("a legal game");
    assert_eq!(restored.position().bits(), game.position().bits());
    assert_eq!(restored.turn(), game.turn());
    assert_eq!(restored.human_side(), Player::White);
    assert_eq!(restored.difficulty(), 4);
}

#[test]
fn finished_games_round_trip_with_their_result() {
    let game = random_game(6, Mode::AiVsAi, 2, 3);
    assert!(game.finished());
    let restored = decode(&encode(&game)).unwrap().into_game().unwrap();
    assert_eq!(restored.score(), game.score());
    assert_eq!(restored.winner(), game.winner());
    assert!(restored.finished());
}

#[test]
fn forced_passes_are_written_and_read_back() {
    let mut with_pass = None;
    for seed in 1..2_000u64 {
        let game = random_game(6, Mode::HumanVsHuman, 1, seed);
        if game.plies().iter().any(|ply| ply.index.is_none()) {
            with_pass = Some(game);
            break;
        }
    }
    let game = with_pass.expect("a game with a forced pass");
    let text = encode(&game);
    assert!(text.contains(" pass"), "passes are written out: {text}");
    let restored = decode(&text).unwrap().into_game().unwrap();
    assert_eq!(restored.position().bits(), game.position().bits());
    assert_eq!(
        restored
            .plies()
            .iter()
            .filter(|p| p.index.is_none())
            .count(),
        game.plies().iter().filter(|p| p.index.is_none()).count()
    );
}

#[test]
fn damaged_files_are_refused() {
    let base =
        "iago-academy-game 1\nboard 8\nmode two-players\ndifficulty 3\nhuman black\nmoves d3\n";
    assert!(decode(base).is_ok());

    // Missing or wrong header.
    assert!(matches!(decode(""), Err(LoadError::NotASaveFile)));
    assert!(matches!(
        decode("iago-academy-game 2\nboard 8\n"),
        Err(LoadError::NotASaveFile)
    ));
    assert!(matches!(
        decode("something else\nboard 8\n"),
        Err(LoadError::NotASaveFile)
    ));

    // Unknown and duplicated keys.
    assert!(matches!(
        decode(&format!("{base}colour red\n")),
        Err(LoadError::Malformed(_))
    ));
    assert!(matches!(
        decode(&base.replace("board 8", "board 8\nboard 8")),
        Err(LoadError::Malformed(_))
    ));

    // Impossible settings.
    assert!(matches!(
        decode(&base.replace("board 8", "board 7")),
        Err(LoadError::Malformed(_))
    ));
    assert!(matches!(
        decode(&base.replace("mode two-players", "mode three-players")),
        Err(LoadError::Malformed(_))
    ));
    assert!(matches!(
        decode(&base.replace("difficulty 3", "difficulty 9")),
        Err(LoadError::Malformed(_))
    ));
    assert!(matches!(
        decode(&base.replace("human black", "human green")),
        Err(LoadError::Malformed(_))
    ));
    assert!(matches!(
        decode(&base.replace("moves d3", "moves z9")),
        Err(LoadError::Malformed(_))
    ));

    // Missing sections.
    for key in ["board", "mode", "difficulty", "human", "moves"] {
        let without: String = base
            .lines()
            .filter(|line| !line.starts_with(key))
            .map(|line| format!("{line}\n"))
            .collect();
        assert!(decode(&without).is_err(), "{key} was optional");
    }
}

#[test]
fn illegal_move_lists_are_refused_even_when_well_formed() {
    // a1 is a corner: never legal on the first move.
    let text =
        "iago-academy-game 1\nboard 8\nmode two-players\ndifficulty 3\nhuman black\nmoves a1\n";
    assert!(matches!(decode(text), Err(LoadError::Illegal(_))));

    // Two moves by the same side in a row is impossible.
    let text =
        "iago-academy-game 1\nboard 8\nmode two-players\ndifficulty 3\nhuman black\nmoves d3 d4\n";
    assert!(matches!(decode(text), Err(LoadError::Illegal(_))));

    // A pass while a move is available.
    let text =
        "iago-academy-game 1\nboard 8\nmode two-players\ndifficulty 3\nhuman black\nmoves pass\n";
    assert!(matches!(decode(text), Err(LoadError::Illegal(_))));
}

#[test]
fn blank_lines_and_extra_spacing_are_tolerated() {
    let text = "iago-academy-game 1\n\nboard   8\nmode  two-players\n\ndifficulty 3\nhuman black\nmoves   d3 c5\n";
    let saved = decode(text).expect("tolerant of spacing");
    assert_eq!(saved.plies.len(), 2);
}

#[test]
fn oversized_files_are_refused_before_parsing() {
    let dir = temp_dir("oversize");
    let path = dir.join("big.iago.txt");
    let padding = "x".repeat(MAX_BYTES as usize + 64);
    fs::write(&path, padding).unwrap();
    assert!(matches!(load_from(&path), Err(LoadError::TooLarge)));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn saving_is_atomic_and_leaves_no_temporary_file() {
    let dir = temp_dir("atomic");
    let path = dir.join("game.iago.txt");
    let mut game = Game::new(6, Mode::HumanVsHuman, 2);
    game.play(game.legal_moves().trailing_zeros() as u8)
        .unwrap();

    save_to(&path, &game).unwrap();
    assert!(path.exists());
    assert!(
        !path.with_extension("tmp").exists(),
        "the temporary file must be renamed away"
    );
    let loaded = load_from(&path).unwrap().into_game().unwrap();
    assert_eq!(loaded.position().bits(), game.position().bits());

    // A second save replaces the first.
    game.play(game.legal_moves().trailing_zeros() as u8)
        .unwrap();
    save_to(&path, &game).unwrap();
    let loaded = load_from(&path).unwrap().into_game().unwrap();
    assert_eq!(loaded.plies().len(), 2);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn saving_creates_the_data_directory() {
    let dir = temp_dir("nested").join("deeper").join("still");
    let path = dir.join("game.iago.txt");
    let game = Game::new(8, Mode::HumanVsAi, 3);
    save_to(&path, &game).unwrap();
    assert!(path.exists());
    fs::remove_dir_all(dir.parent().unwrap().parent().unwrap()).ok();
}

#[test]
fn a_missing_file_is_an_input_output_error() {
    let dir = temp_dir("missing");
    let path = dir.join("nothing-here.iago.txt");
    assert!(matches!(load_from(&path), Err(LoadError::Io(_))));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_snapshot_carries_the_settings() {
    let mut game = Game::new(10, Mode::HumanVsHuman, 5);
    game.set_human_side(Player::White);
    let saved = SavedGame::of(&game);
    assert_eq!(saved.size, 10);
    assert_eq!(saved.mode, Mode::HumanVsHuman);
    assert_eq!(saved.difficulty, 5);
    assert_eq!(saved.human_side, Player::White);
    assert!(saved.plies.is_empty());
    let text = encode(&game);
    assert!(text.contains("board 10"));
    assert!(text.contains("mode two-players"));
    assert_eq!(persist::FORMAT_VERSION, 1);
}

#[test]
fn recorded_players_are_derived_from_the_position() {
    // The file does not record who moved; the replay works it out, so a hand
    // edited file cannot invent a turn order.
    let text =
        "iago-academy-game 1\nboard 8\nmode two-players\ndifficulty 3\nhuman black\nmoves d3 c5\n";
    let saved = decode(text).unwrap();
    assert_eq!(
        saved.plies,
        vec![
            Ply {
                player: Player::Black,
                index: Some(19),
            },
            Ply {
                player: Player::White,
                index: Some(34),
            },
        ]
    );
}


#[test]
fn view_preferences_survive_restart_and_reject_invalid_input() {
    let dir = temp_dir("view");
    let path = dir.join("view-settings.txt");
    let view = persist::ViewSettings {
        high_contrast: true, reduced_motion: true, show_coordinates: false,
    };
    view.save(&path).unwrap();
    assert_eq!(persist::ViewSettings::load(&path).unwrap(), view);
    let default = persist::ViewSettings::default();
    default.save(&path).unwrap();
    assert_eq!(persist::ViewSettings::load(&path).unwrap(), default);
    fs::write(&path, "iago-view 2\n").unwrap();
    assert!(persist::ViewSettings::load(&path).is_err());
    fs::write(&path, "x".repeat(129)).unwrap();
    assert!(persist::ViewSettings::load(&path).is_err());
    fs::remove_dir_all(dir).unwrap();
}
