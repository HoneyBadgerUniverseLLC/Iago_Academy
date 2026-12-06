---
description: Native GNU/Hurd i386 port
---
# GNU/Hurd

After desktop baseline, target Debian GNU/Hurd i386 with Rust 1.85-compatible core and lightweight native X11/CLI front end if egui is unsuitable. Study existing TesseraGrid Hurd patterns read-only; do not touch its workspace, VM configuration, disk or apt sources. Verify actual i686-unknown-hurd-gnu compilation and linking, u128 support, stack/memory costs, native library availability. Use independent rendering buffers, bounded updates, keyboard-first interaction and graceful pointer/resize handling. Keep threads/timers optional where Hurd limits dictate. Build all native binaries in isolated guest directory and package hurd-i386 .deb with accurate dependencies, license, desktop entry and checksums. Verify rules and search parity, interactive play as regular user under available X11/XFCE, package clean install/upgrade, no forced package operations. Do not claim full XFCE or compatibility unless actually verified. Ask owner before installing or changing the running session. No release without approval.
