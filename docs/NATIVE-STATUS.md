# Native development status

Baseline: local development/5.0-native at 9aa61ed, from published Python v4.0.1 (merge 10c77b2). Canonical repository James-HoneyBadger/Iago_Academy. Python release remains stable and untouched. Maintainer has approved Rust/egui and long-term support for every HB Universe OS, GNU/Hurd and FreeBSD.

## Verified before handoff

- Core: native/engine, dependency-free no_std, forbid unsafe, u128 board representation, 6/8/10 boards.
- Rules: 310 deterministic Python v4.0.1 reference positions (8 forced passes, 18 terminal), published 8x8 perft depths 1–6 (4, 12, 56, 244, 1396, 8200).
- Search: baseline integer heuristic, iterative deepening, alpha-beta, caller-supplied bounded transposition storage, exact endgames, node budgets and cancellation callback.
- Rust 1.85 debug tests: 7 integration test cases passed, including 15 generated endgame comparisons against brute force (five per board size); optimized tests passed before the final conservative transposition-bound adjustment; final debug tests and current-toolchain clippy passed. Re-run both profiles at the next gate.
- Mac has Rust 1.85.0, 1.90.0 and 1.95.0 available; fmt/clippy on current toolchain. Cached eframe 0.37.0 declares Rust 1.95. Desktop dependency choice not yet qualified.
- Python 4.0.1 previously passed 434 local tests, all 16 CI jobs and maintainer's interactive macOS acceptance. Stable wheel/source release is published.

## Outstanding

No native desktop GUI yet. Current heuristic is intentionally simpler than Python; difficulty, evaluation, opening-book, principal-variation and user-facing engine parity remain outstanding. Broader cache/cancellation, forced-pass and resource profiling needed. No FreeBSD, Hurd or HB OS native Iago builds have been qualified. A no_std crate does not guarantee actual target support.

## Handoff gate

Complete engine review and parity work, then implement the first playable desktop vertical slice. Preserve the separate core build and stable release. Record evidence and stop for owner acceptance of the native desktop candidate. Use subsequent prompts for feature parity and ports.

Append dated milestone evidence below; do not erase previous results.
