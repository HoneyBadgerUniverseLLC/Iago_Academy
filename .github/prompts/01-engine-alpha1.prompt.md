---
description: Complete native search engine qualification and parity
---
# Alpha 1 — engine

Review native/engine/src/lib.rs, search.rs, tests and the reference src/iago/{core,ai}. Re-run existing 310 fixtures, perft and debug/release tests on Rust 1.85. Add reproducible fixture generation with provenance from v4.0.1 and deterministic samples for all sizes, legal moves, flips, pass, terminal, replay and endgame. Extend fixed-depth cache/no-cache and independent brute-force comparisons over midgames and endgames, including collisions, cancellation during search, zero budgets, near-full boards, invalid input, tie breaking and depth semantics. Measure stack and table sizes; guard impractical perft depth and recursion/node budgets where exposed to users.

Implement documented integer evaluation components (mobility, potential mobility, frontier, corners, near-corner penalties, anchored edge stability, discs and parity) with tests against Python; account for integer rounding and explicit score scaling. Port opening book with existing MIT attribution and validated legal choices. Provide five meaningful difficulty presets with bounded work, seeded reproducible random choice, principal variation, depth/node statistics and exact endgame score decoding. Do not promise identical timed search moves or identical strength without evidence. For each difference from Python, explain why and record a fixture. Prefer safe, inspectable code over speculative optimization.

Keep rules/search no_std, dependency-free and allocation-free, caller-provided table and cancellation. Separate host time/thread adapters. Add deterministic performance harness with fixed positions, node counts and latency; report comparable results against Python without exaggeration. Run Rust 1.85 and current compiler fmt/clippy/debug/release tests; record limitations and commit locally.
