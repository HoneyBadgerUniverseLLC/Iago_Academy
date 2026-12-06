---
description: Gizmo/OS native RP6502 edition
---
# Gizmo/OS

After desktop baseline, inspect actual Gizmo/OS and RP6502 SDK/ABI read-only, distinguishing native 6502 work from RP2040 helper services. Do not assume RIA/VGA can run arbitrary code or parallel search. Decide supported language/target with measured feasibility: a small native equivalent is acceptable where Rust cannot target the CPU; use shared reference fixtures. Focus on classic 6x6/8x8, bounded low-memory rules/search, keyboard, optional mouse/gamepad when supported, stable graphics (no visible clearing), optional sound and curated lessons/puzzles. Budget CPU cycles, RAM, storage, search depth and stack; verify forced passes and exact small endgames. Investigate opt-in HB Link only when actual supported transport exists. Build package/program using the documented SDK, validate emulator where practical and actual hardware with owner approval. Do not modify the OS, firmware or RIA/VGA, or flash devices without explicit permission. Keep platform-specific capability limits and a repeatable qualification checklist.
