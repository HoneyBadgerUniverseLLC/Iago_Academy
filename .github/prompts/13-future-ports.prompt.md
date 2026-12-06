---
description: Add any future Honey Badger OS through the shared porting contract
---
# Future platform ports

Every HB Universe OS is in long-term scope. Use a target-by-target capability matrix covering CPU/ABI/compiler, memory/storage, input/display/audio, timers, concurrency, networking and packaging. Reuse no_std Rust when supported, or implement independently tested native rules for constrained CPUs. Shared golden fixtures and versioned game/puzzle formats are the contract. Set explicit tiers: rules/CLI; playable board; Academy lessons/puzzles; full desktop analysis/lab where practical. Verify exact target build, parity, resource use, interactive play, packaging, license, documentation and maintainer acceptance. Never confuse an emulator, host build or cross-compile with verified target behavior. No unapproved writes to other OS repos or device flashing.
