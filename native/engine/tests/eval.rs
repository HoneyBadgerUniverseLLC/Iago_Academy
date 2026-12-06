//! Evaluation parity with the Python v4.0.1 reference.
//!
//! The fixtures are recorded by `tools/generate_eval_fixtures.py` from
//! `src/iago/ai/evaluation.py`, component by component, so a mismatch points at
//! the term that drifted instead of only at the total.

use iago_engine::eval::{components, corner_tables, stability, terminal_score, weights};
use iago_engine::{Player, Position};

fn player(text: &str) -> Player {
    match text {
        "1" => Player::Black,
        "2" => Player::White,
        other => panic!("invalid player {other}"),
    }
}

fn number(text: &str) -> i64 {
    text.trim().parse().expect("integer field")
}

fn bitmap(text: &str) -> u128 {
    text.trim().parse().expect("bitmap field")
}

#[test]
fn components_match_python_reference() {
    let mut lines = 0;
    for line in include_str!("fixtures/eval-python-v4.0.1.csv")
        .lines()
        .filter(|line| !line.starts_with('#') && !line.starts_with("size,"))
    {
        let fields: Vec<&str> = line.split(',').collect();
        assert_eq!(fields.len(), 16, "{line}");
        let size: u8 = fields[0].parse().unwrap();
        let position = Position::from_bits(
            size,
            bitmap(fields[1]),
            bitmap(fields[2]),
            player(fields[3]),
        )
        .unwrap();
        let parts = components(position);
        let table = [
            ("empties", i64::from(parts.empties), number(fields[4])),
            ("mobility", i64::from(parts.mobility), number(fields[5])),
            ("potential", i64::from(parts.potential), number(fields[6])),
            ("frontier", i64::from(parts.frontier), number(fields[7])),
            (
                "empty_corners",
                i64::from(parts.empty_corners),
                number(fields[8]),
            ),
            (
                "corner_value",
                i64::from(parts.corner_value),
                number(fields[9]),
            ),
            ("x_penalty", i64::from(parts.x_penalty), number(fields[10])),
            ("c_penalty", i64::from(parts.c_penalty), number(fields[11])),
            ("stable", i64::from(parts.stable), number(fields[12])),
            ("discs", i64::from(parts.discs), number(fields[13])),
            ("parity", i64::from(parts.parity), number(fields[14])),
            ("score", i64::from(parts.score()), number(fields[15])),
        ];
        for (name, actual, expected) in table {
            assert_eq!(actual, expected, "{name} differs on {line}");
        }
        lines += 1;
    }
    assert!(lines > 500, "only {lines} evaluation fixtures");
}

#[test]
fn terminal_scores_match_python_reference() {
    for line in include_str!("fixtures/terminal-python-v4.0.1.csv")
        .lines()
        .filter(|line| !line.starts_with('#') && !line.starts_with("own_discs"))
    {
        let fields: Vec<i64> = line.split(',').map(|f| f.trim().parse().unwrap()).collect();
        assert_eq!(
            i64::from(terminal_score(fields[0] as u32, fields[1] as u32)),
            fields[2],
            "{line}"
        );
    }
}

#[test]
fn weights_interpolate_like_the_reference() {
    assert_eq!(weights(48), iago_engine::eval::OPENING_WEIGHTS);
    assert_eq!(weights(64), iago_engine::eval::OPENING_WEIGHTS);
    assert_eq!(weights(12), iago_engine::eval::ENDGAME_WEIGHTS);
    assert_eq!(weights(0), iago_engine::eval::ENDGAME_WEIGHTS);
    // Midpoint of the interpolation band, from the Python reference.
    let middle = weights(30);
    assert_eq!(middle.mobility, 117);
    assert_eq!(middle.corner, 210);
    assert_eq!(middle.parity, 17);
}

#[test]
fn corner_tables_and_stability_match_the_reference() {
    for size in [6u8, 8, 10] {
        let tables = corner_tables(size);
        assert_eq!(tables.corners.count_ones(), 4);
        assert_eq!(tables.x_squares.count_ones(), 4);
        assert_eq!(tables.c_squares.count_ones(), 8);
        assert_eq!(tables.corners & tables.x_squares, 0);
        assert_eq!(tables.corners & tables.c_squares, 0);
    }
    // A full top row from the top-left corner is anchored. Each of the two
    // owned corners scores 6 for itself plus 2 for the six discs reachable
    // along the row: 2 * (6 + 2 * 7) = 40. The column walks stop immediately
    // because the second row is empty.
    let row = 0b1111_1111u128;
    assert_eq!(stability(row, 8), 40);
    assert_eq!(stability(0, 8), 0);
}

#[test]
fn square_priorities_match_python_reference() {
    use iago_engine::search::square_priority;
    let mut rows = 0;
    for line in include_str!("fixtures/priority-python-v4.0.1.csv")
        .lines()
        .filter(|line| !line.starts_with('#') && !line.starts_with("size,"))
    {
        let fields: Vec<i64> = line.split(',').map(|f| f.trim().parse().unwrap()).collect();
        let size = fields[0] as u8;
        let table = square_priority(size);
        let squares = usize::from(size) * usize::from(size);
        for index in 0..squares {
            assert_eq!(
                i64::from(table[index]),
                fields[index + 1],
                "size {size} square {index}"
            );
        }
        rows += 1;
    }
    assert_eq!(rows, 3, "expected one row per supported board size");
}

#[test]
fn square_priorities_rank_the_corners_and_x_squares_first_and_last() {
    use iago_engine::search::square_priority;
    for size in [6u8, 8, 10] {
        let table = square_priority(size);
        let n = i32::from(size);
        let corner = table[0];
        assert!(table.iter().all(|&value| value <= corner), "size {size}");
        // The square diagonally inside a corner is the one to avoid.
        assert!(table[(n + 1) as usize] < 0);
        assert!(table[(n + 1) as usize] < table[(n + 2) as usize]);
    }
}
