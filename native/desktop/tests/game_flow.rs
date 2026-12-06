//! End-to-end game flow: session plus worker, exactly as the window drives them.
//!
//! The interface loop is: poll the worker, take forced passes, ask the engine
//! when it is the engine's turn, play the reply. This test runs that loop
//! without a window so a full game can be checked quickly.

use std::time::Duration;

use iago_desktop::session::{Game, Mode, Turn};
use iago_desktop::worker::{Request, Worker};
use iago_engine::levels::get_level;

#[test]
fn computer_against_computer_plays_a_whole_game() {
    let mut game = Game::new(6, Mode::AiVsAi, 2);
    let mut worker = Worker::new();
    let mut plies = 0;

    while !game.finished() {
        match game.next_turn() {
            Turn::ForcedPass => game.pass().expect("forced pass"),
            Turn::Engine => {
                let level = game.level();
                let token = worker.start(Request {
                    token: 0,
                    position: game.position(),
                    level,
                    seed: game.next_seed(),
                    time_limit: Duration::from_millis(150),
                    table_slots: 1 << 13,
                });
                let reply = worker.wait().expect("a reply");
                assert_eq!(reply.token, token);
                match reply.best {
                    Some(index) => game.play(index).expect("the engine played a legal move"),
                    None => game.pass().expect("the engine passed legally"),
                }
            }
            Turn::Human => panic!("an all-computer game asked for a human move"),
            Turn::Finished => break,
        }
        plies += 1;
        assert!(plies < 200, "the game did not finish");
    }

    assert!(game.finished());
    let (black, white) = game.score();
    // A game can finish with squares left over when neither side can move.
    assert!(black + white <= 36);
    assert!(game.position().is_terminal());
    assert!(game.winner().is_some());
    let replay = Game::with_plies(6, Mode::AiVsAi, 2, game.plies()).expect("the game replays");
    assert_eq!(replay.score(), game.score());
}

#[test]
fn a_finished_game_survives_a_save_and_load_round_trip() {
    let mut game = Game::new(6, Mode::AiVsAi, 1);
    let mut state = 7u64;
    while !game.finished() {
        let moves = game.legal_moves();
        if moves == 0 {
            game.pass().unwrap();
            continue;
        }
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut rest = moves;
        for _ in 0..(state % u64::from(moves.count_ones())) {
            rest &= rest - 1;
        }
        game.play(rest.trailing_zeros() as u8).unwrap();
    }
    let saved: Vec<_> = game.plies().to_vec();
    let loaded = Game::with_plies(6, Mode::AiVsAi, 1, &saved).unwrap();
    assert_eq!(loaded.score(), game.score());
    assert_eq!(loaded.winner(), game.winner());
    assert!(loaded.finished());

    // A record with one move removed must also load, in a live position.
    let truncated = Game::with_plies(6, Mode::AiVsAi, 1, &saved[..saved.len() - 1]).unwrap();
    assert!(!truncated.finished());
    let _ = get_level(truncated.difficulty());
}
