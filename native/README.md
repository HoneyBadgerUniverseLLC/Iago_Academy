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
cargo run --release          # or: ./target/release/iago-academy
```

Bundle for macOS (writes `dist/Iago Academy.app`):

```sh
cd native/desktop
./tools/bundle-macos.sh         # add --open to launch it afterwards
```

Version and usage:

```sh
iago-academy --version
iago-academy --help
```

The first build needs the network once, to fetch the graphics crates. After
that the application runs offline; it never opens a socket.

## Saved games

One autosave file is written after every move, pass, undo and redo, then read
back on the next launch. The format is small, versioned and line oriented:

```text
iago-academy-game 1
board 8
mode player-vs-computer
difficulty 3
human black
moves d3 c5 f6 e3
```

It lives in the platform data directory (`~/Library/Application Support/Iago
Academy` on macOS, `%APPDATA%\Iago Academy` on Windows, `$XDG_DATA_HOME` or
`~/.local/share/iago-academy` elsewhere). Set `IAGO_DATA_DIR` to use a different
directory, which is how the tests and side-by-side profiles stay out of your real
one. Reads are bounded to 64 KiB and at most 400 plies, unknown or duplicated
keys are rejected, and every recorded move is replayed against the rules before
the game is accepted, so a damaged or hand-edited file is refused rather than
loaded into an illegal position. Writes go through a temporary file and a rename.

## Licences

`native/THIRD-PARTY.md` is generated from `cargo metadata` and lists every
dependency of both workspaces with the licence it declares. Regenerate it after
any dependency change; CI fails if the committed file is stale:

```sh
python3 native/tools/licence_report.py
```

## Continuous integration

`.github/workflows/native.yml` runs the engine on Linux, macOS and Windows with
Rust 1.85 and stable (tests in debug and release, clippy, formatting, and a
`thumbv7em-none-eabihf` check to prove the `no_std` claim), the desktop crate
with its pinned toolchain on macOS and Linux (tests, clippy, release build and
the macOS bundle), and the licence inventory check.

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
