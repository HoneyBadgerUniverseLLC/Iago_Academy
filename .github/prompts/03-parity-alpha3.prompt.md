---
description: Restore stable edition feature parity and safe local persistence
---
# Alpha 3 — complete desktop game

After accepted Alpha 2, inventory all v4.0.1 capabilities and 434 Python tests. Make a feature parity matrix and prioritize game correctness, undo/redo, clocks (off/stopwatch/blitz), replay, move history, analysis, stats, achievements, settings, themes and optional sound. Add accessible menus/dialogs and explicit errors. Keep all 6/8/10 and three modes.

Implement bounded v3/v4 JSON import and validated replay with pass handling, schema and type validation, finite clock values, safe path selection, atomic writes, no silent overwrite, recoverable settings, local game library. Document migration with separate native profile; never mutate the original Python data. Roundtrip synthetic fixtures, corrupt/truncated/oversized input tests, backwards-compatible export where feasible. Ensure cancel/undo/load/new game invalidates pending searches and reviews. Preserve exact scoring and game result statistics. Provide headless CLI and local help. Cross-platform tests, source and installed build checks, owner acceptance. No release.
