# Architecture

VI Launcher is a two-crate Rust workspace with a strict separation between the engine
(`vi-core`) and the command line (`vi-launcher`).

## Crates

### `vi-core`

Pure library, no CLI parsing and no hidden I/O outside explicit paths.

| Module | Responsibility |
|---|---|
| `checksum` | Streaming SHA-256 file hashing, digest normalization, `VerificationSummary`. |
| `config` | `RuntimeConfig` load/save/validate with atomic JSON writes. |
| `diagnostics` | `run_diagnostics()` read-only health checks and `DiagnosticReport`. |
| `error` | Typed `ViError` enum (`thiserror`) used across all modules. |
| `installer` | `build_plan`, `apply_plan`, receipt load/save, `verify_install`, `repair_plan`. |
| `launcher` | `build_launch_spec` (no process spawn) and `spawn`. |
| `manifest` | Manifest structs, validation, component selection, topological order. |
| `mods` | Mod discovery, state file, dependency resolution, cycles and conflicts. |
| `paths` | `InstallPaths` layout plus traversal-safe path and slug validation. |
| `profile` | `Profile`, `ProfileStore`, renderer/resolution validation, argument generation. |
| `servers` | Server catalog parsing, validation, filtering and sorting. |
| `version` | Semver parsing, release channels and requirement checks. |

### `vi-launcher`

- `src/lib.rs` — clap command model, dispatch, text/JSON renderers and tests.
- `src/main.rs` — thin entrypoint mapping errors to a non-zero exit code.

## Install data flow

```text
manifest.json
   │  Manifest::from_file()  → schema/path/hash/dependency validation
   ▼
select_components()           → transitive deps + deterministic topological order
   ▼
build_plan()                  → PlanAction::{EnsureDir, Copy, VerifyExisting}
   │  source hash check (if target exists and matches → VerifyExisting)
   ▼
apply_plan()                  → verify source SHA-256 → temp copy → rename
   │                           → write .vi/receipt.json
   ▼
verify_install()              → re-hash installed files against receipt
repair_plan()                 → rebuild plan for missing/modified files
```

## Launch data flow

```text
manifest.json + profile + vi-launcher.json
   │
   ├── validate entrypoint stays inside root and exists
   ├── profile.to_args() → deterministic CLI flags
   ├── ModManager::resolve_order() → dependency-first enabled mod list
   └── env: VI_ROOT, VI_MOD_DIR, VI_PROFILE, VI_MODS, VI_LANGUAGE
   ▼
LaunchSpec ──(dry-run)──▶ print
           └─(real)─────▶ Command::spawn()
```

## Design constraints

- **No implicit network access** in `vi-core`; every input is a local file.
- **No execution during install/verify/doctor/servers**.
- **All relative paths validated** before joining onto the install root.
- **Deterministic ordering** for components and mods (alphabetical tie-breaks).
- **Typed errors** rather than stringly-typed failures.
- **Unit tests colocated** with modules; `cargo test --workspace` covers engine and CLI.
