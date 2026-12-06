//! Opening book and difficulty presets.

use iago_engine::book::{lines, lookup, name_for, BOOK_SIZE};
use iago_engine::levels::{get_level, Level, DIFFICULTY_NAMES, LEVELS, MAX_DIFFICULTY};
use iago_engine::{Player, Position};

#[test]
fn every_line_replays_legally() {
    for line in lines() {
        let mut position = Position::new(BOOK_SIZE).unwrap();
        for (ply, &index) in line.moves.iter().enumerate() {
            let expected = if ply % 2 == 0 {
                Player::Black
            } else {
                Player::White
            };
            assert_eq!(position.turn(), expected, "{} ply {ply}", line.name);
            assert_ne!(
                position.legal_moves() & (1u128 << index),
                0,
                "{} move {ply} is illegal",
                line.name
            );
            position = position.play(index).unwrap();
        }
        assert!(!position.is_terminal(), "{} ends a game early", line.name);
    }
    assert!(lines().len() >= 10, "the book lost its lines");
}

#[test]
fn lookup_walks_the_lines_and_then_stops() {
    let line = lines()[0];
    for length in 1..line.moves.len() {
        assert_eq!(
            lookup(BOOK_SIZE, &line.moves[..length]),
            Some(line.moves[length])
        );
        assert_eq!(name_for(BOOK_SIZE, &line.moves[..length]), Some(line.name));
    }
    assert_eq!(lookup(BOOK_SIZE, line.moves), None);
    assert_eq!(name_for(BOOK_SIZE, line.moves), Some(line.name));
    assert_eq!(lookup(BOOK_SIZE, &[]), Some(line.moves[0]));
    assert_eq!(
        lookup(BOOK_SIZE, &[0, 1, 2]),
        None,
        "unrelated history is not a book line"
    );
    assert_eq!(lookup(6, &line.moves[..1]), None, "the book is 8x8 only");
    assert_eq!(name_for(10, &line.moves[..1]), None);
}

#[test]
fn first_move_of_every_line_is_a_legal_opening_move() {
    let start = Position::new(BOOK_SIZE).unwrap();
    for line in lines() {
        assert_ne!(
            start.legal_moves() & (1u128 << line.moves[0]),
            0,
            "{} does not start with a legal move",
            line.name
        );
    }
}

#[test]
fn five_presets_in_ascending_order() {
    assert_eq!(MAX_DIFFICULTY, 5);
    assert_eq!(
        DIFFICULTY_NAMES,
        ["Easy", "Medium", "Hard", "Expert", "Master"]
    );
    assert_eq!(LEVELS.len(), 5);
    for (index, level) in LEVELS.iter().enumerate() {
        assert_eq!(level.number as usize, index + 1);
        assert_eq!(level.name, DIFFICULTY_NAMES[index]);
        assert!(!level.description.is_empty());
        if index > 0 {
            let weaker: &Level = &LEVELS[index - 1];
            assert!(level.depth >= weaker.depth, "{} depth", level.name);
            assert!(level.nodes >= weaker.nodes, "{} budget", level.name);
            assert!(
                level.exact_empties >= weaker.exact_empties,
                "{} endgame",
                level.name
            );
        }
        assert!(
            level.nodes > 0 || level.is_random(),
            "{} has no budget",
            level.name
        );
    }
}

#[test]
fn only_the_first_preset_plays_at_random() {
    assert!(get_level(1).is_random());
    for number in 2..=MAX_DIFFICULTY {
        assert!(!get_level(number).is_random());
    }
}

#[test]
fn difficulty_numbers_are_clamped() {
    assert_eq!(get_level(0).number, 1);
    assert_eq!(get_level(200).number, MAX_DIFFICULTY);
    assert_eq!(get_level(3).number, 3);
}

#[test]
fn limits_are_seeded_by_the_caller() {
    let level = get_level(4);
    let limits = level.limits(99);
    assert_eq!(limits.seed, 99);
    assert_eq!(limits.depth, level.depth);
    assert_eq!(limits.nodes, level.nodes);
    assert_eq!(limits.exact_empties, level.exact_empties);
    assert_eq!(limits.noise, level.noise);
}
