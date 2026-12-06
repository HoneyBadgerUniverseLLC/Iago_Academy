# Native Iago Academy

Two workspaces live here, deliberately separate:

| Path | What it is | Toolchain |
| --- | --- | --- |
| `engine/` | Portable Reversi rules and search. `no_std`, no dependencies, no allocator, no clock, no threads. | Rust 1.85 |
| `desktop/` | The egui/eframe window. Depends on `engine` by path. | Rust 1.95 (`rust-toolchain.toml`) |

The split keeps the desktop graphics stack from raising the portable engine's
minimum compiler, and lets every future front end (other Honey Badger Universe
systems, GNU/Hurd, FreeBSD, small boards) reuse the engine unchanged.

## Commands

Engine — tests on both toolchains, then format and lint:

```sh
cd native
cargo +1.85.0 test -p iago-engine
cargo +1.85.0 test --release -p iago-engine
cargo test -p iago-engine
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
```

Engine — deterministic benchmark of fixed positions:

```sh
cargo run --release --example bench -p iago-engine
python3 engine/tools/bench_python.py     # the same positions in Python
```

Desktop — tests, then launch:

```sh
cd native/desktop
cargo test
cargo run --release
```

The first launch needs the network once, to fetch the graphics crates. After
that the application runs offline; it never opens a socket.

## Regenerating fixtures

Both scripts write into `engine/tests/fixtures/` and are safe to re-run:

```sh
python3 engine/tools/generate_eval_fixtures.py    # evaluation parity, from Python v4.0.1
python3 engine/tools/generate_book_table.py       # prints the Rust opening-book table
```

## What the engine promises

* Rules for 6×6, 8×8 and 10×10 boards, with no `unsafe` and no dependencies.
* An evaluation that reproduces the Python v4.0.1 score exactly, term by term
  (see `engine/tests/eval.rs`, 578 recorded positions).
* Deterministic search: the same position, limits and seed give the same move.
  Caller-supplied transposition table, principal-variation buffer, node budget
  and cancellation callback; no allocation anywhere in a search.
* Exact endgames, a bounded principal variation and a decoded final disc
  difference once a position is solved.

## What it does not promise

* Identical *timed* search results to the Python edition. The engine has no
  clock; presets bound nodes, and the desktop worker adds a wall-clock budget on
  top. Node counts and chosen moves between the two editions will differ.
* Identical node counts at equal depth: the transposition tables are different
  data structures. Scores at a fixed depth do match on the recorded benchmark
  positions.
* Any claim about strength on constrained hardware. The 10×10 board is the
  hardest endgame; a full solve is out of reach on a small device and the node
  budget exists precisely so the interface can stop.
