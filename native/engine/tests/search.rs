//! Search behaviour: exactness, determinism, budgets, cancellation and the
//! principal variation.
//!
//! The reference for "correct" is an independent brute-force negamax written
//! here, not the search under test, so a shared bug cannot hide.

use iago_engine::search::{exact_difference, random_move, search, Limits};
use iago_engine::{Player, Position};

fn brute(p: Position) -> i32 {
    let mut m = p.legal_moves();
    if m == 0 {
        if p.is_terminal() {
            let (b, w) = p.score();
            return if p.turn() == Player::Black {
                b as i32 - w as i32
            } else {
                w as i32 - b as i32
            };
        }
        return -brute(p.pass().unwrap());
    }
    let mut best = -101;
    while m != 0 {
        let i = m.trailing_zeros() as u8;
        m &= m - 1;
        best = best.max(-brute(p.play(i).unwrap()));
    }
    best
}

/// Deterministic pseudo-random playout, stopping with *empties* squares left.
fn playout(size: u8, seed: u64, empties: u32) -> Position {
    let mut p = Position::new(size).unwrap();
    let mut r = seed | 1;
    while p.empty_count() > empties && !p.is_terminal() {
        let m = p.legal_moves();
        if m == 0 {
            p = p.pass().unwrap();
            continue;
        }
        r = r
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let mut moves = m;
        for _ in 0..(r % u64::from(m.count_ones())) {
            moves &= moves - 1;
        }
        p = p.play(moves.trailing_zeros() as u8).unwrap();
    }
    p
}

#[test]
fn exact_endgames_match_brute_force() {
    for n in [6, 8, 10] {
        for seed in 0..5u64 {
            let p = playout(n, seed * 7919 + 1, 5);
            let mut table = vec![None; 4096];
            let mut pv = [0u8; 64];
            let out = search(
                p,
                Limits {
                    depth: 1,
                    exact_empties: 5,
                    ..Limits::default()
                },
                &mut table,
                &mut pv,
                || false,
            );
            assert!(out.exact, "size {n} seed {seed} not solved");
            assert_eq!(exact_difference(out), Some(brute(p)));
            if let Some(i) = out.best {
                assert_eq!(-brute(p.play(i).unwrap()), brute(p));
            }
        }
    }
}

#[test]
fn midgame_and_near_full_solves_match_brute_force() {
    for n in [6u8, 8] {
        for seed in 0..3u64 {
            for empties in [5u32, 7, 8] {
                if empties >= u32::from(n) * u32::from(n) {
                    continue;
                }
                let p = playout(n, seed * 104_729 + 3, empties);
                let mut table = vec![None; 1 << 13];
                let out = search(
                    p,
                    Limits {
                        depth: 1,
                        exact_empties: empties as u8,
                        ..Limits::default()
                    },
                    &mut table,
                    &mut [],
                    || false,
                );
                assert_eq!(
                    exact_difference(out),
                    Some(brute(p)),
                    "size {n} seed {seed} empties {empties}"
                );
            }
        }
    }
}

#[test]
fn cache_does_not_change_fixed_depth_scores() {
    for n in [6, 8, 10] {
        let p = Position::new(n).unwrap();
        let p = p.play(p.legal_moves().trailing_zeros() as u8).unwrap();
        let limits = Limits {
            depth: 5,
            ..Limits::default()
        };
        let a = search(p, limits, &mut [], &mut [], || false);
        let b = search(p, limits, &mut vec![None; 1024], &mut [], || false);
        assert_eq!((a.best, a.score, a.depth), (b.best, b.score, b.depth));
    }
}

#[test]
fn small_and_colliding_tables_are_safe() {
    let p = playout(8, 12345, 12);
    let limits = Limits {
        depth: 6,
        ..Limits::default()
    };
    let clean = search(p, limits, &mut vec![None; 65_536], &mut [], || false);
    for slots in [1usize, 2, 7, 31] {
        let squeezed = search(p, limits, &mut vec![None; slots], &mut [], || false);
        assert_eq!(clean.score, squeezed.score, "{slots} slots");
        assert_eq!(clean.best, squeezed.best, "{slots} slots");
    }
}

#[test]
fn repeated_searches_are_identical() {
    let p = playout(8, 777, 20);
    let limits = Limits {
        depth: 6,
        nodes: 200_000,
        exact_empties: 8,
        ..Limits::default()
    };
    let first = search(p, limits, &mut vec![None; 8192], &mut [0u8; 32], || false);
    let second = search(p, limits, &mut vec![None; 8192], &mut [0u8; 32], || false);
    assert_eq!(first, second);
}

#[test]
fn noise_is_reproducible_from_the_seed() {
    let p = playout(8, 4242, 40);
    let base = Limits {
        depth: 1,
        noise: 90,
        seed: 11,
        ..Limits::default()
    };
    let a = search(p, base, &mut [], &mut [], || false);
    let b = search(p, base, &mut [], &mut [], || false);
    assert_eq!(a, b);
    let quiet = search(p, Limits { noise: 0, ..base }, &mut [], &mut [], || false);
    assert_eq!(
        quiet.best, a.best,
        "noise must not have scrambled depth one"
    );
    // The noise is applied, so at least one other seed shifts the score.
    let mut shifted = false;
    for seed in 0..8u64 {
        let noisy = search(p, Limits { seed, ..base }, &mut [], &mut [], || false);
        shifted |= noisy.score != quiet.score;
        assert_eq!(noisy.best, quiet.best);
    }
    assert!(shifted, "noise never changed a score");
}

#[test]
fn principal_variation_is_legal_and_starts_with_the_best_move() {
    for seed in 0..4u64 {
        let p = playout(8, seed * 31 + 5, 10);
        let mut table = vec![None; 1 << 14];
        let mut pv = [0u8; 32];
        let out = search(
            p,
            Limits {
                depth: 12,
                exact_empties: 12,
                ..Limits::default()
            },
            &mut table,
            &mut pv,
            || false,
        );
        assert!(out.exact);
        assert!(out.pv_len > 0, "seed {seed} produced no variation");
        assert_eq!(Some(pv[0]), out.best);
        let mut replay = p;
        for &index in &pv[..out.pv_len] {
            let moves = replay.legal_moves();
            assert_ne!(
                moves & (1u128 << index),
                0,
                "seed {seed}: pv move {index} is illegal at ply"
            );
            replay = replay.play(index).unwrap();
            if replay.legal_moves() == 0 && !replay.is_terminal() {
                replay = replay.pass().unwrap();
            }
        }
        // The variation is bounded by what the table retained, so it may stop
        // early; every move it does contain must be playable.
        assert!(out.pv_len <= usize::from(out.depth));
    }
}

#[test]
fn bounded_and_pre_cancelled_search() {
    let p = Position::new(8).unwrap();
    let limits = Limits {
        depth: 30,
        nodes: 80,
        ..Limits::default()
    };
    let a = search(p, limits, &mut [], &mut [], || false);
    assert_eq!(a.nodes, 80);
    assert!(a.interrupted);
    assert!(a.depth > 0);

    let b = search(p, limits, &mut [], &mut [], || true);
    assert_eq!(b.nodes, 0);
    assert_eq!(b.depth, 0);
    assert!(b.interrupted);
    assert!(p.play(b.best.unwrap()).is_ok());
}

#[test]
fn cancellation_mid_search_keeps_a_legal_move() {
    let p = playout(8, 99, 24);
    let mut visits = 0u32;
    let out = search(
        p,
        Limits {
            depth: 24,
            ..Limits::default()
        },
        &mut vec![None; 4096],
        &mut [],
        || {
            visits += 1;
            visits > 5_000
        },
    );
    assert!(out.interrupted);
    let best = out.best.expect("a legal fallback move");
    assert!(p.play(best).is_ok());
}

#[test]
fn zero_budget_returns_immediately() {
    let p = Position::new(10).unwrap();
    let out = search(
        p,
        Limits {
            depth: 40,
            nodes: 0,
            ..Limits::default()
        },
        &mut [],
        &mut [],
        || true,
    );
    assert_eq!(out.nodes, 0);
    assert!(out.interrupted);
}

#[test]
fn terminal_draw_and_pass() {
    let p = Position::from_bits(6, (1 << 18) - 1, ((1 << 18) - 1) << 18, Player::Black).unwrap();
    let a = search(
        p,
        Limits {
            depth: 4,
            ..Limits::default()
        },
        &mut [],
        &mut [],
        || false,
    );
    assert_eq!(exact_difference(a), Some(0));
    assert_eq!(a.best, None);

    let p = Position::from_bits(6, 1 << 1, 1 << 0, Player::Black).unwrap();
    assert_eq!(p.legal_moves(), 0);
    let a = search(
        p,
        Limits {
            depth: 2,
            ..Limits::default()
        },
        &mut [],
        &mut [],
        || false,
    );
    assert_eq!(a.best, None);
    assert_eq!(a.depth, 2);
}

#[test]
fn random_moves_are_legal_and_seeded() {
    let p = Position::new(8).unwrap();
    let a = random_move(p, 7);
    let b = random_move(p, 7);
    assert_eq!(a, b);
    assert!(p.play(a.unwrap()).is_ok());
    let none = Position::from_bits(6, (1 << 18) - 1, ((1 << 18) - 1) << 18, Player::Black).unwrap();
    assert_eq!(random_move(none, 1), None);
}

#[test]
fn depth_semantics_are_honest() {
    // Depth 1 must look exactly one placement ahead: the score is the best
    // static evaluation of a child, which must match the evaluator exactly.
    let p = playout(6, 31337, 20);
    let out = search(
        p,
        Limits {
            depth: 1,
            ..Limits::default()
        },
        &mut [],
        &mut [],
        || false,
    );
    assert_eq!(out.depth, 1);
    assert!(!out.exact);
    let mut moves = p.legal_moves();
    let mut expected = i32::MIN;
    while moves != 0 {
        let i = moves.trailing_zeros() as u8;
        moves &= moves - 1;
        let child = p.play(i).unwrap();
        let value = -iago_engine::eval::evaluate(child);
        expected = expected.max(value);
    }
    assert_eq!(out.score, expected);
}

#[test]
fn noise_never_disturbs_a_solved_endgame() {
    for seed in 0..4u64 {
        let p = playout(6, seed * 7 + 3, 5);
        for noise in [0i32, 90, 400] {
            let mut table = vec![None; 4096];
            let out = search(
                p,
                Limits {
                    depth: 1,
                    exact_empties: 5,
                    noise,
                    seed,
                    ..Limits::default()
                },
                &mut table,
                &mut [],
                || false,
            );
            assert!(out.exact);
            assert_eq!(
                exact_difference(out),
                Some(brute(p)),
                "seed {seed} noise {noise}"
            );
            assert_eq!(out.score % 1000, 0, "solved scores stay on the disc grid");
        }
    }
}
