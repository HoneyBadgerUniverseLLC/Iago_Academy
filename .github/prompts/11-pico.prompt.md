---
description: Pico/OS native PicoCalc edition
---
# Pico/OS

After portable desktop baseline, read the actual Pico/OS SDK, module/package ABI and PicoCalc board capabilities from published sources. No desktop dependencies, no Python runtime. Determine supported RP2350 target, memory map, stack and storage constraints. Investigate no_std core with target-specific intrinsics; if it cannot fit, implement compact native equivalent with shared conformance fixtures. Start with 6x6/8x8, bounded integer evaluation, fixed memory and capped search/stack, responsiveness to keyboard and screen, flicker-free rendering, local puzzles and optional portable saves. Use static allocation or caller-provided storage, avoid expensive dynamic allocations; no hidden background network. Measure peak RAM, flash, latency and stack against actual device budgets; provide deterministic test vectors and SDK build instructions. Package in supported module format, test with SDK and actual hardware only after explicit permission. Preserve existing firmware and never flash unapproved. Defer unsupported large boards or Academy features transparently.
