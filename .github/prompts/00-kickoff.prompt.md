---
description: Start Iago Academy native development and first playable desktop candidate
---
# Start Iago Academy 5.0

Read START-HERE.md, AGENTS.md, .github/copilot-instructions.md, docs/NATIVE-ROADMAP.md, docs/NATIVE-STATUS.md and prompts 01 and 02. Check the current branch and tree; do not discard work. Start from the actual native engine and the published Python v4.0.1 reference.

Execute, not merely plan: complete the Alpha 1 engine review and parity gate, then create the first usable Rust/egui desktop vertical slice (Alpha 2). If the Alpha 1 gate cannot be met, fix what is possible and report the real blocker; do not conceal a gap. The first desktop candidate must have playable 6x6, 8x8 and 10x10 Reversi, local human/human and human/AI, legal-move markers, score/turn, forced passes, new game, undo, difficulty, responsive keyboard/mouse controls, accessible cell names, optional hints, reduced motion and a muted Contemporary Classic theme. Add AI/AI play when the same worker and model are qualified. Build, test and launch in an isolated synthetic profile on the Mac; do not touch existing games or the stable release. Make local commits and document results, then stop for the maintainer's desktop acceptance.

Do not jump to Academy features or device ports before this gate. No publication, hardware flashing, unattended long-running work or modification of other projects.
