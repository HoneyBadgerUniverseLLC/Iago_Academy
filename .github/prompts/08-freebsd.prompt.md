---
description: Native FreeBSD port and packaging
---
# FreeBSD

After desktop baseline is accepted, inspect available FreeBSD target and toolchain read-only. Verify native Rust build for appropriate architecture (including the existing ARM64 guest if available), core conformance, search limits and egui support; if desktop dependencies fail, choose lightweight native front end/CLI. No Linux emulation requirement. Use synthetic profiles, X11/Wayland according to actual environment. Document dependencies, supported versions, display/audio/input, resource use and test procedure. Prepare native pkg/ports-style metadata, license, checksum, staging and clean install/upgrade/remove. No VM changes or privileged installs without owner approval; do not submit a ports patch or use private Bugzilla credentials without explicit authorization. Native compilation alone is not acceptance.
