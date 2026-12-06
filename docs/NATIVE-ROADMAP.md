# Iago Academy 5.0 — native development

The approved direction is Rust and egui/eframe. Keep v4.0.1 and its Python
implementation available until native parity is demonstrated; do not change
the Python package identifier, saved-data directory or published release tags.

1. Alpha 1: dependency-free rules, move generation, evaluation, alpha-beta,
   transposition tables, exact endgames, independent cancellable search requests.
   Compare against the Python reference and published perft counts.
2. Alpha 2: egui desktop board, local play, AI, themes, keyboard and reduced
   motion, responsive layout; verify native macOS, Linux and Windows.
3. Alpha 3: v3/v4 JSON import, roundtrip, undo, clocks, analysis and statistics;
   do not overwrite existing Python-edition data during migration.
4. Beta 1: lessons, curated licensed puzzles, opening explorer, position editor,
   explainable coaching and game library.
5. Beta 2: deterministic fixed-depth engine experiments, self-play, tournaments,
   profiling and reproducible benchmarks.
6. RC and stable: security/dependency/license review, test matrix, accessibility
   and interactive testing, desktop bundles with hashes. Explicit maintainer approval.

The first native rules crate uses u128 for all supported board sizes and no
external dependencies; Rust 1.85 minimum for the core. The desktop dependency
selection is separate: locally cached eframe 0.37.0 requires Rust 1.95,
which is installed, but compatibility and licensing must be verified before
adopting it. FreeBSD is a qualification target, not a claim. Offline by default.
No published release or Python replacement at the rules-only milestone.
