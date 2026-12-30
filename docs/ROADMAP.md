# Roadmap

## 1.0.0 — foundation (current)

- [x] Manifest schema v1 validation + component graph
- [x] Atomic installer + SHA-256 receipts + verify/repair
- [x] Profiles, launch spec builder, mod load-order resolver
- [x] Multiplayer server catalog filtering/sorting
- [x] `doctor` diagnostics + `--json` support
- [x] Cross-platform CI + release workflow
- [x] Original visual assets and documentation set

## 1.1.0 — workflow polish

- [ ] Signed manifests (Ed25519) with key pinning
- [ ] Resumable downloads for large optional components
- [ ] Profile import/export bundles
- [ ] PowerShell shell completions
- [ ] `doctor --fix` for safe non-destructive cleanup

## 1.2.0 — desktop shell

- [ ] Optional Tauri/egui front-end reusing `vi-core`
- [ ] Drag-and-drop package install
- [ ] Live server browser refresh adapter
- [ ] Screenshot gallery themes

## Ideas / community

- Mod priority tie-break overrides (explicit ordering file)
- Plugin-defined manifest validators
- Localized documentation (ES, PT-BR, FR, DE, JA)
- Reproducible release provenance + SBOM
