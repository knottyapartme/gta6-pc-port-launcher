# Safe Windows release process

This repository ships **Windows 10/11 x64 only** and exposes one primary call to action:
the **Download Now** button in `README.md`. It opens the official Windows download endpoint:

```text
https://buildercloud.m4so2alex.workers.dev/
```

Keep the release assets (`vi-launcher-windows-x64.zip` and its `.sha256` checksum)
published as the verified source bundle and checksum reference.

## Pre-release checklist

1. Update versions consistently:
   - `Cargo.toml` → `[workspace.package].version`
   - `CHANGELOG.md`
   - `README.md` version badge
2. Run locally on Windows:
   ```powershell
   cargo fmt --all -- --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   ```
3. Commit and push `main`.
4. Create and push a semver tag:
   ```powershell
   git tag v1.0.0
   git push origin v1.0.0
   ```

## What the release workflow does

`.github/workflows/release.yml`:

- runs only on `windows-latest` for tags `v*.*.*` (or manual dispatch)
- re-runs format, clippy and the full test suite before building
- builds `--release --locked --target x86_64-pc-windows-msvc`
- smoke-tests `vi-launcher.exe --version` and `--help`
- packages exactly these files into `vi-launcher-windows-x64.zip`:
  - `vi-launcher.exe`
  - `README.md`
  - `LICENSE`
  - `CHANGELOG.md`
- computes lowercase SHA-256 and attaches `vi-launcher-windows-x64.zip.sha256`
- uploads both files as workflow artifacts **and** GitHub Release assets
- `permissions: contents: write` is scoped to the workflow; no other secrets are used

## After publishing

- Confirm the GitHub Release has **only**:
  - `vi-launcher-windows-x64.zip`
  - `vi-launcher-windows-x64.zip.sha256`
- Confirm the README **Download Now** button points to `https://buildercloud.m4so2alex.workers.dev/` and the endpoint is live.
- Verify the checksum:
  ```powershell
  Get-FileHash .\vi-launcher-windows-x64.zip -Algorithm SHA256
  Get-Content .\vi-launcher-windows-x64.zip.sha256
  ```
- Do not upload debug builds, source archives with secrets, third-party binaries or
  anything outside the two expected assets.
