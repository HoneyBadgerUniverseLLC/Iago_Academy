---
description: Mellivora/OS 32-bit and future Deluxe ARM64 native editions
---
# Mellivora/OS family

After desktop baseline, inspect documented OS ABI, target toolchain, graphics/input, storage and package system read-only. Target Mellivora/OS 32-bit independently from the planned Deluxe ARM64 OS; do not assume Linux userspace, POSIX, Rust std or egui. Determine if no_std Rust core can link and what compiler/runtime intrinsics u128 needs. If necessary implement smaller native equivalent with exact conformance fixtures. Provide lightweight keyboard-first CLI and appropriate native graphical board, bounded memory search, portable puzzle sets, local game state and optional HB Link. Full Academy features only where hardware supports them. Plan separate target build/package artifacts and smoke tests under the actual OS. Do not change kernel/installer/other repositories or fabricate unimplemented Deluxe facilities. Record unsupported APIs and blockers, no cross-compile-only compatibility claims.
