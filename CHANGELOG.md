# Changelog

All notable changes to VI Launcher are documented here. Format follows Keep a Changelog
and the project uses semantic versioning.

## [1.0.0] — 2026-12-30

### Added

- Rust workspace with `vi-core` engine crate and `vi-launcher` CLI crate.
- Manifest schema v1 validation: identifiers, semver, portable paths, SHA-256 digests,
  component/file references, dependency graph cycle detection.
- Deterministic component selection with transitive dependencies and topological order.
- Install planner with dry-run plans, atomic temp+rename writes, executable permissions
  on Windows and `.vi/receipt.json` integrity receipts.
- Receipt-based verification and repair planning.
- JSON launch profiles (`auto` / `dx12` / `vulkan`, resolution, FPS cap, args, env, mods).
- Mod manager with `mod.json` discovery, enable state, dependency resolution, conflict
  detection and file presence checks.
- Multiplayer server catalog parsing, validation, filtering and sorting.
- `doctor` diagnostics with text and `--json` output.
- Windows-only GitHub Actions CI and a safe tagged release workflow that publishes
  `vi-launcher-windows-x64.zip` with a SHA-256 checksum file.
- Original banner, icon, social preview and UI/CLI screenshots under `assets/`.
- Documentation: architecture, manifest format, configuration, security model, development.

### Security

- Strict path traversal protection for all manifest/mod paths.
- Source files hashed before copy; mismatches abort before destination writes.
- No network calls in the engine; crash logs remain local.
