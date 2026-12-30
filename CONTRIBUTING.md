# Contributing to VI Launcher

Thanks for helping make community PC port setup safer and more predictable!

## Ground rules

- Be respectful — see [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md).
- Do **not** include game files, executables, copyrighted assets or DRM bypass code.
- Keep the engine offline: `vi-core` must not perform network calls.
- Never execute package files from tests or CI.

## Development flow

1. Fork and create a focused branch (`feat/mod-priority`, `fix/receipt-path`, …).
2. Make changes with tests in `crates/vi-core/src/*` or `crates/vi-launcher/src/lib.rs`.
3. Run:
   ```powershell
   cargo fmt --all -- --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   ```
4. Open a pull request describing the behavior change and test coverage.

## Commit style

Use conventional-style prefixes when practical: `feat:`, `fix:`, `docs:`, `test:`,
`chore:`, `ci:`. Keep commits scoped and readable.

## Good first issues

- Additional manifest metadata validation tests
- Profile presets for common resolutions
- More server catalog filters / CLI examples
- Documentation polish and translations

## Security issues

Do not open public issues for vulnerabilities — follow [`SECURITY.md`](SECURITY.md).
