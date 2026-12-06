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

## Long-term platform mandate (maintainer, December 6, 2026)

Iago Academy is intended for every Honey Badger Universe OS, plus GNU/Hurd
and FreeBSD, alongside macOS, Windows and Linux. Future HB operating systems
are included in this direction. Platform support is an explicit roadmap goal,
not an assertion that all ports already work.

| Target | Intended approach |
|---|---|
| macOS, Windows, Linux | Full Rust/egui desktop Academy |
| FreeBSD | Native Rust/egui where qualified; independent native fallback if needed |
| Debian GNU/Hurd i386 | Rust 1.85-compatible engine and lightweight native X11/CLI front end if egui is unavailable |
| Mellivora/OS (32-bit) | Native lightweight CLI and graphical front end where supported |
| Mellivora/OS Deluxe | Native desktop/CLI front end appropriate to the eventual ARM64 platform |
| Pico/OS (PicoCalc) | Resource-bounded native game, lessons and puzzles; use supported target toolchain |
| Gizmo/OS (RP6502) | Resource-bounded native game and teaching tools, appropriate to 6502/RP2040 capabilities |
| Future HB Universe OSs | Reuse portable rules, fixtures and formats; qualify on actual target |

Keep rules, search, lesson/puzzle content, persistence formats and UI separated.
The rules crate should remain allocation-free and dependency-free, with a
path to no_std; optional search tables, threading, timers, files and desktop
dependencies must stay outside the portable rules boundary. Consider bounded
memory and integer-only evaluation for constrained devices. Do not require
eframe on every platform. Where native Rust cannot target the OS or processor,
implement a small native equivalent against the shared conformance fixtures
rather than relying on a desktop compatibility layer.

Use portable, versioned interchange formats and deterministic fixed-depth
fixtures across implementations. HB Link interoperability is optional,
local-first and opt-in. No cloud service or mandatory network dependency.
Preserve MIT licensing, attribution, and the Contemporary Classic design
where display capabilities allow. Define explicit capability tiers; the full
desktop feature set is not required on every embedded system.

Complete the native desktop baseline first, then qualify each port separately
with target-specific build, rules/search parity, memory/performance checks,
package or firmware artifacts, and maintainer acceptance. Do not flash hardware,
modify another OS repository or claim compatibility without authorization and
actual verification.

### Engine baseline evidence

The native core is now no_std, forbids unsafe code and uses no external crates
or heap allocations. The caller supplies optional bounded transposition storage
and a cancellation callback. The baseline implements integer evaluation,
iterative-deepening negamax/alpha-beta, forced passes, node budgets and exact
endgame scoring. Debug and optimized tests passed on macOS with Rust 1.85;
310 reference positions (including 8 forced passes and 18 terminal positions),
published depth-1–6 perft counts, exact endgames checked against a brute-force
reference on each board size, cache/no-cache comparison and cancellation tests.

The current heuristic is deliberately simpler than the Python edition;
full evaluation, difficulty, opening-book and principal-variation parity,
broader benchmarks, stack/memory profiling and target-device qualification
remain required. no_std is an architectural property, not proof that a
particular embedded target compiles or runs the engine.
