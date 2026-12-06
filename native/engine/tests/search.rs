use iago_engine::search::{exact_difference, search, Limits};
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
#[test]
fn exact_endgames_match_brute_force() {
    for n in [6, 8, 10] {
        for seed in 0..5u64 {
            let mut p = Position::new(n).unwrap();
            let mut r = seed + 1;
            while p.empty_count() > 5 && !p.is_terminal() {
                let mut m = p.legal_moves();
                if m == 0 {
                    p = p.pass().unwrap();
                    continue;
                }
                r = r.wrapping_mul(6364136223846793005).wrapping_add(1);
                for _ in 0..(r % u64::from(m.count_ones())) {
                    m &= m - 1;
                }
                p = p.play(m.trailing_zeros() as u8).unwrap();
            }
            let mut table = vec![None; 4096];
            let out = search(
                p,
                Limits {
                    depth: 1,
                    nodes: 0,
                    exact_empties: 5,
                },
                &mut table,
                || false,
            );
            assert_eq!(exact_difference(out), Some(brute(p)));
            if let Some(i) = out.best {
                assert_eq!(-brute(p.play(i).unwrap()), brute(p));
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
            nodes: 0,
            exact_empties: 0,
        };
        let a = search(p, limits, &mut [], || false);
        let b = search(p, limits, &mut vec![None; 1024], || false);
        assert_eq!((a.best, a.score, a.depth), (b.best, b.score, b.depth));
    }
}
#[test]
fn bounded_and_pre_cancelled_search() {
    let p = Position::new(8).unwrap();
    let limits = Limits {
        depth: 30,
        nodes: 80,
        exact_empties: 0,
    };
    let a = search(p, limits, &mut [], || false);
    assert_eq!(a.nodes, 80);
    assert!(a.interrupted);
    assert!(a.depth > 0);
    let b = search(p, limits, &mut [], || true);
    assert_eq!(b.nodes, 0);
    assert_eq!(b.depth, 0);
    assert!(b.interrupted);
    assert!(p.play(b.best.unwrap()).is_ok());
}
#[test]
fn terminal_draw_and_pass() {
    let p = Position::from_bits(6, (1 << 18) - 1, ((1 << 18) - 1) << 18, Player::Black).unwrap();
    let a = search(
        p,
        Limits {
            depth: 4,
            nodes: 0,
            exact_empties: 0,
        },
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
            nodes: 0,
            exact_empties: 0,
        },
        &mut [],
        || false,
    );
    assert_eq!(a.best, None);
    assert_eq!(a.depth, 2);
}
