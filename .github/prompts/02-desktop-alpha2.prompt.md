---
description: Build the first playable Rust/egui desktop application
---
# Alpha 2 — desktop

After Alpha 1 gate, create a native egui/eframe application. Keep desktop dependencies outside the Rust 1.85 engine lock/build boundary (separate workspace/manifest if necessary). Verify actual eframe API and MSRV, select minimal suitable features including accessible widgets, default fonts and native rendering, review dependencies and licenses, commit lockfile. Never assume FreeBSD/Hurd supports that graph. No Python runtime, mandatory network or bundled web app.

Use Iago Academy visible branding, retain established package/data identifiers for the old edition. Create traditional compact menus, coherent toolbar/status, responsive board with readable coordinates/discs, a muted light default and high-contrast option, keyboard focus and arrow navigation with Enter to play, shortcuts, accessible names and textual feedback. Respect disabled sound and reduced-motion; avoid flashing, unnecessary animation and idle repaint. Preserve board geometry and click alignment during resize and DPI changes. Implement local human/human and human/AI, optionally AI/AI, all sizes, legal markers, current turn/score, forced pass, finish state, hints, undo/redo, new game and difficulty. Keep session model independent from egui. Use worker-owned cancellable search, bounded resources and stale-result token; no UI blocking on expensive search. Add isolated state-transition and cancellation tests.

Build and launch macOS candidate with disposable profile. Test resizing, keyboard and pointer, mode changes, AI turns, pass and undo, close/reopen, reduced motion. Verify automated build on other supported platforms when possible; explicitly distinguish compilation from interactive acceptance. Document exact launch/test command, record results and wait for owner approval.
