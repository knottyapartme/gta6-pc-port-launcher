# Development guide

## Prerequisites

- Rust **1.80+** (stable) and Cargo
- `rustfmt` and `clippy` components
- Optional: `cargo-nextest` for faster local runs

## Local checks

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo check --workspace --all-targets
```

## Workspace layout

- `crates/vi-core` — engine library with module-local unit tests
- `crates/vi-launcher` — clap CLI + library dispatch + CLI parse tests
- `examples/` — sample manifests, profiles, mod folders and server catalogs
- `docs/` — architecture, manifest, config, security and release docs
- `assets/` — original banner, icon, social preview and UI/CLI screenshots

## Adding a command

1. Add the clap variant in `crates/vi-launcher/src/lib.rs`.
2. Put reusable logic in `vi-core` (with unit tests), not in CLI handlers.
3. Support `--json` by deriving `Serialize` on report structs.
4. Keep output deterministic; avoid printing secrets or absolute home paths unexpectedly.
5. Run `cargo fmt`, `cargo clippy -D warnings`, `cargo test --workspace`.

## Style rules

- Validate every external path with `validate_relative_path` / `validate_slug`.
- Prefer typed `ViError` variants over string errors.
- Never panic on user-supplied JSON or filesystem state.
- Use atomic temp+rename for writes outside tests.
- Keep `vi-core` free of CLI formatting and network code.
