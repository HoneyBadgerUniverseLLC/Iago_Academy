//! Deterministic performance harness.
//!
//! Fixed positions, fixed budgets, no clock inside the engine and no threading:
//! the only variable is the machine, so two runs of the same build can be
//! compared honestly. The Python edition can be measured on the same positions
//! with `tools/bench_python.py`; node counts are not expected to be identical
//! because the two transposition tables are different data structures, so the
//! harness prints the raw numbers rather than a single ratio.
//!
//! Run with:
//!
//! ```text
//! cargo run --release --example bench -p iago-engine
//! ```

use std::time::Instant;

use iago_engine::levels::LEVELS;
use iago_engine::search::{search, Limits};
use iago_engine::Position;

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

fn label(p: Position) -> String {
    let (black, white) = p.bits();
    format!(
        "{}x{} empties={} black={black:x} white={white:x} turn={:?}",
        p.size(),
        p.size(),
        p.empty_count(),
        p.turn()
    )
}

fn main() {
    let mut table = vec![None; 1 << 18];
    let mut pv = [0u8; 64];
    println!("# native iago-engine benchmark");
    println!(
        "# table entry {} bytes; 262144 slots = {:.1} MiB; search frame has no arrays",
        std::mem::size_of::<iago_engine::search::Entry>(),
        262_144.0 * std::mem::size_of::<iago_engine::search::Entry>() as f64 / (1024.0 * 1024.0)
    );
    println!("position,label,depth,exact,nodes,millis,nps,best,score,pv");

    let cases: Vec<(Position, Limits)> = vec![
        (
            Position::new(8).unwrap(),
            Limits {
                depth: 8,
                seed: 1,
                ..Limits::default()
            },
        ),
        (
            playout(8, 1, 40),
            Limits {
                depth: 8,
                seed: 1,
                ..Limits::default()
            },
        ),
        (
            playout(8, 2, 24),
            Limits {
                depth: 10,
                seed: 2,
                ..Limits::default()
            },
        ),
        (
            playout(8, 3, 14),
            Limits {
                depth: 24,
                exact_empties: 14,
                seed: 3,
                ..Limits::default()
            },
        ),
        (
            playout(6, 4, 12),
            Limits {
                depth: 12,
                exact_empties: 12,
                seed: 4,
                ..Limits::default()
            },
        ),
        (
            playout(10, 5, 60),
            Limits {
                depth: 6,
                seed: 5,
                ..Limits::default()
            },
        ),
    ];

    for (position, limits) in &cases {
        let started = Instant::now();
        let out = search(*position, *limits, &mut table, &mut pv, || false);
        let elapsed = started.elapsed();
        let millis = elapsed.as_secs_f64() * 1_000.0;
        let nps = out.nodes as f64 / elapsed.as_secs_f64().max(f64::MIN_POSITIVE);
        let variation: Vec<String> = pv[..out.pv_len].iter().map(u8::to_string).collect();
        println!(
            "{label:?},depth-{depth},{exact},{nodes},{millis:.3},{nps:.0},{best},{score},{pv}",
            label = label(*position),
            depth = out.depth,
            exact = out.exact,
            nodes = out.nodes,
            millis = millis,
            nps = nps,
            best = out.best.map_or("pass".to_string(), |i| i.to_string()),
            score = out.score,
            pv = variation.join(" ")
        );
    }

    println!();
    println!("# difficulty presets on one midgame position");
    println!("level,name,nodes,millis,nps,depth,exact,best,score");
    let position = playout(8, 9, 34);
    for level in LEVELS.iter() {
        if level.is_random() {
            continue;
        }
        let started = Instant::now();
        let out = search(position, level.limits(20), &mut table, &mut pv, || false);
        let elapsed = started.elapsed();
        let nps = out.nodes as f64 / elapsed.as_secs_f64().max(f64::MIN_POSITIVE);
        println!(
            "{},\"{}\",{},{:.3},{:.0},{},{},{},{}",
            level.number,
            level.name,
            out.nodes,
            elapsed.as_secs_f64() * 1_000.0,
            nps,
            out.depth,
            out.exact,
            out.best.map_or("pass".to_string(), |i| i.to_string()),
            out.score
        );
    }
}
