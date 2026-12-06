//! Session rules: legal play, forced passes, undo, redo and completion.
//!
//! None of these tests need a window, a graphics context or a thread.

use iago_desktop::app::{parse_square, square_name};
use iago_desktop::session::{Choice, Game, Mode, Ply, Turn};
use iago_desktop::theme::{self, Palette, contrast_ratio};
use iago_engine::Player;
use iago_engine::search::Entry;

fn buffers() -> (Vec<Option<Entry>>, [u8; 64]) {
    (vec![None; 1 << 14], [0u8; 64])
}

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

#[test]
fn a_new_game_starts_in_the_right_state() {
    let game = Game::new(8, Mode::HumanVsAi, 3);
    assert_eq!(game.size(), 8);
    assert_eq!(game.turn(), Player::Black);
    assert_eq!(game.score(), (2, 2));
    assert_eq!(game.legal_moves().count_ones(), 4);
    assert!(!game.finished());
    assert_eq!(game.next_turn(), Turn::Human);
    assert_eq!(game.winner(), None);
    assert!(!game.can_undo() && !game.can_redo());
}

#[test]
fn illegal_moves_are_refused_and_legal_ones_recorded() {
    let mut game = Game::new(8, Mode::HumanVsHuman, 3);
    assert_eq!(game.play(0), Err("That square is not a legal move."));
    assert_eq!(game.plies().len(), 0);

    let index = game.legal_moves().trailing_zeros() as u8;
    game.play(index).unwrap();
    assert_eq!(game.plies().len(), 1);
    assert_eq!(game.turn(), Player::White);
    assert_eq!(game.last_move(), Some(index));
    assert_eq!(game.score(), (4, 1));
}

#[test]
fn undo_removes_the_computer_reply_and_redo_replays_it() {
    let mut game = Game::new(8, Mode::HumanVsAi, 3);
    let first = game.legal_moves().trailing_zeros() as u8;
    game.play(first).unwrap();
    // The computer's reply is recorded by the interface, not the session.
    let reply = game.legal_moves().trailing_zeros() as u8;
    game.play(reply).unwrap();
    assert_eq!(game.plies().len(), 2);
    assert_eq!(game.next_turn(), Turn::Human);

    assert!(game.undo());
    assert_eq!(
        game.plies().len(),
        0,
        "undo returns the board to the player"
    );
    assert!(game.can_redo());

    assert!(game.redo());
    assert_eq!(game.plies().len(), 1, "redo replays one ply at a time");
    assert!(game.redo());
    assert_eq!(game.plies().len(), 2);
    assert!(!game.redo());
}

#[test]
fn undo_in_two_player_mode_steps_back_one_ply() {
    let mut game = Game::new(6, Mode::HumanVsHuman, 2);
    let first = game.legal_moves().trailing_zeros() as u8;
    game.play(first).unwrap();
    assert!(game.undo());
    assert_eq!(game.plies().len(), 0);
    assert_eq!(game.turn(), Player::Black);
    assert!(!game.undo());
}

#[test]
fn undo_after_finish_is_allowed() {
    let mut game = random_game(6, Mode::HumanVsHuman, 2, 11);
    assert!(game.finished());
    assert_eq!(game.next_turn(), Turn::Finished);
    assert!(game.winner().is_some());
    let before = game.plies().len();
    assert!(game.undo());
    assert_eq!(game.plies().len(), before - 1);
    assert!(!game.finished());
}

#[test]
fn passing_is_only_allowed_without_a_move() {
    let mut game = Game::new(8, Mode::HumanVsHuman, 3);
    assert_eq!(game.play(63), Err("That square is not a legal move."));
    assert_eq!(
        game.pass(),
        Err("A move is available, so passing is not allowed.")
    );
}

#[test]
fn a_forced_pass_is_detected_and_recorded() {
    // Find a real game that reaches a forced pass, then rebuild it from its
    // recorded plies: the same path a saved game takes.
    let mut found = None;
    for seed in 1..4_000u64 {
        let game = random_game(6, Mode::HumanVsHuman, 1, seed);
        for (count, ply) in game.plies().iter().enumerate() {
            if ply.index.is_none() {
                let prefix: Vec<Ply> = game.plies()[..=count].to_vec();
                let rebuilt =
                    Game::with_plies(6, Mode::HumanVsHuman, 1, &prefix).expect("legal prefix");
                found = Some(rebuilt);
                break;
            }
        }
        if found.is_some() {
            break;
        }
    }
    let game = found.expect("a forced pass within a random 6x6 game");
    assert_eq!(
        game.turn(),
        Player::White,
        "Black passed, so White is to move"
    );
    assert_eq!(game.plies().last().unwrap().index, None);
}

#[test]
fn finished_games_report_a_result_and_refuse_moves() {
    let mut game = random_game(6, Mode::HumanVsHuman, 2, 5);
    assert!(game.finished());
    assert_eq!(game.next_turn(), Turn::Finished);
    let result = game.winner().expect("a finished game has a result");
    let (black, white) = game.score();
    assert_eq!(black + white, 36);
    match result {
        Some(Player::Black) => assert!(black > white),
        Some(Player::White) => assert!(white > black),
        None => assert_eq!(black, white),
    }
    assert!(game.play(0).is_err());
    assert!(game.pass().is_err());
}

#[test]
fn loading_validates_the_recorded_history() {
    let mut game = Game::new(6, Mode::HumanVsHuman, 3);
    let first = game.legal_moves().trailing_zeros() as u8;
    game.play(first).unwrap();
    let plies = game.plies().to_vec();

    let loaded = Game::with_plies(6, Mode::HumanVsHuman, 3, &plies).unwrap();
    assert_eq!(loaded.position().bits(), game.position().bits());
    assert_eq!(loaded.turn(), game.turn());

    let broken = vec![Ply {
        player: Player::Black,
        index: Some(0),
    }];
    assert!(Game::with_plies(6, Mode::HumanVsHuman, 3, &broken).is_err());

    let out_of_turn = vec![Ply {
        player: Player::White,
        index: Some(first),
    }];
    match Game::with_plies(6, Mode::HumanVsHuman, 3, &out_of_turn) {
        Err("recorded move is out of turn") => {}
        Ok(_) => panic!("an out-of-turn record was accepted"),
        Err(other) => panic!("unexpected error {other:?}"),
    }
}

#[test]
fn modes_decide_who_plays_each_side() {
    assert!(!Mode::HumanVsHuman.is_engine(Player::Black, Player::Black));
    assert!(Mode::HumanVsAi.is_engine(Player::White, Player::Black));
    assert!(!Mode::HumanVsAi.is_engine(Player::Black, Player::Black));
    assert!(Mode::AiVsAi.is_engine(Player::Black, Player::Black));
}

#[test]
fn engine_choice_uses_the_opening_book_when_allowed() {
    let mut game = Game::new(8, Mode::HumanVsAi, 3);
    let (mut table, mut pv) = buffers();
    let choice = game.choose(&mut table, &mut pv, 1);
    match choice {
        Choice::Book { index, .. } => assert!(game.is_legal(index)),
        other => panic!("expected a book move, got {other:?}"),
    }
    assert!(game.level().use_book);
}

#[test]
fn random_level_plays_a_legal_move_and_repeats() {
    let mut game = Game::new(8, Mode::HumanVsAi, 1);
    let (mut table, mut pv) = buffers();
    let first = game.choose(&mut table, &mut pv, 42);
    let again = game.choose(&mut table, &mut pv, 42);
    assert_eq!(first, again, "the same seed must give the same move");
    assert!(game.is_legal(first.index().unwrap()));
    assert!(matches!(first, Choice::Random { .. }));
}

#[test]
fn search_level_returns_statistics_and_a_legal_move() {
    let mut game = Game::new(8, Mode::HumanVsAi, 2);
    let (mut table, mut pv) = buffers();
    let choice = game.choose(&mut table, &mut pv, 7);
    match choice {
        Choice::Search {
            index,
            depth,
            nodes,
            pv,
            ..
        } => {
            assert!(game.is_legal(index));
            assert_eq!(depth, 1);
            assert!(nodes > 0);
            assert!(!pv.is_empty());
        }
        other => panic!("expected a search result, got {other:?}"),
    }
}

#[test]
fn squares_have_readable_names() {
    assert_eq!(square_name(8, 0), "a1");
    assert_eq!(square_name(8, 27), "d4");
    assert_eq!(square_name(8, 63), "h8");
    assert_eq!(square_name(10, 99), "j10");
    for index in 0..64u8 {
        assert_eq!(parse_square(8, &square_name(8, index)), Some(index));
    }
    assert_eq!(parse_square(8, "z9"), None);
    assert_eq!(parse_square(8, "a0"), None);
    assert_eq!(parse_square(8, "a"), None);
}

#[test]
fn palette_meets_contrast_guidance() {
    for palette in [Palette::classic(), Palette::high_contrast()] {
        let body = contrast_ratio(palette.ink, palette.paper);
        assert!(body >= 7.0, "body text contrast {body}");
        let muted = contrast_ratio(palette.ink_muted, palette.paper);
        assert!(muted >= 4.5, "secondary text contrast {muted}");
        // A disc must be distinguishable from both square colours, either by
        // its fill or by its outline.
        for board in [palette.board_light, palette.board_dark] {
            let black = contrast_ratio(palette.disc_black, board)
                .max(contrast_ratio(palette.disc_stroke.color, board));
            let white = contrast_ratio(palette.disc_white, board)
                .max(contrast_ratio(palette.disc_stroke.color, board));
            assert!(black >= 3.0, "black disc contrast {black}");
            assert!(white >= 3.0, "white disc contrast {white}");
        }
        let discs = contrast_ratio(palette.disc_black, palette.disc_white);
        assert!(
            discs >= 7.0,
            "the two sides must be easy to tell apart: {discs}"
        );
    }
    assert_eq!(theme::ACCENT, Palette::classic().accent);
}

#[test]
fn shortcuts_only_fire_when_the_command_is_available() {
    use eframe::egui::Key;
    use iago_desktop::app::{Shortcut, shortcut};

    let mut game = Game::new(8, Mode::HumanVsHuman, 3);
    assert_eq!(shortcut(Key::N, &game), Some(Shortcut::NewGame));
    assert_eq!(shortcut(Key::H, &game), Some(Shortcut::Hint));
    assert_eq!(shortcut(Key::U, &game), None, "nothing to undo yet");
    assert_eq!(shortcut(Key::R, &game), None, "nothing to redo yet");
    assert_eq!(shortcut(Key::P, &game), None, "a move is available");

    let first = game.legal_moves().trailing_zeros() as u8;
    game.play(first).unwrap();
    assert_eq!(shortcut(Key::U, &game), Some(Shortcut::Undo));
    game.undo();
    assert_eq!(shortcut(Key::R, &game), Some(Shortcut::Redo));
}
