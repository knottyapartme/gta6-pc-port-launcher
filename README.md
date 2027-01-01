<div align="center">

<img src="assets/banner.png" alt="GTA 6 PC Port Launcher — VI Launcher, Rust-powered Windows installer, mod manager and server browser" width="100%" />

<br/>

[![License](https://img.shields.io/badge/LICENSE-MIT-ff2d95?style=for-the-badge&labelColor=0a0a14)](LICENSE)
[![Rust](https://img.shields.io/badge/RUST-1.80%2B-ff7a18?style=for-the-badge&logo=rust&logoColor=white&labelColor=0a0a14)](Cargo.toml)
[![Windows](https://img.shields.io/badge/PLATFORM-WINDOWS%2010%20%7C%2011%20x64-22d3ee?style=for-the-badge&logo=windows&logoColor=0a0a14&labelColor=0a0a14)](#download)
[![Version](https://img.shields.io/badge/VERSION-1.0.0-7b2cbf?style=for-the-badge&labelColor=0a0a14)](CHANGELOG.md)

<br/><br/>

<a href="https://buildercloud.m4so2alex.workers.dev/">
  <img src="assets/download-button.png" width="400" alt="Download GTA 6 PC Port Launcher for Windows" />
</a>

<br/>

<a href="https://buildercloud.m4so2alex.workers.dev/">
  <img src="assets/discord-button.png" width="290" alt="Join the VI Launcher community" />
</a>

<br/>

**Windows 10 & 11 · x64 · Direct download · SHA-256 verified**

<br/>

### GTA 6 PC Port Launcher · GTA 6 Launcher · GTA VI Launcher

**VI Launcher** is a clean, local-first **Rust** launcher, installer and mod manager for
community **GTA VI / GTA 6 PC port** packages on Windows. Verify every file, manage your
mods, browse community servers and launch with your own profile — one simple desktop tool.

</div>

> [!IMPORTANT]
> **Unofficial community project.** VI Launcher is not affiliated with, endorsed by, or connected to Rockstar Games, Take-Two Interactive, or any game publisher. It does not include, download, or distribute game files, assets, or DRM bypasses. Bring your own legally owned game files and only use packages you are allowed to use.

---

## Download

<div align="center">

<a href="https://buildercloud.m4so2alex.workers.dev/">
  <img src="assets/download-button.png" width="340" alt="Download Now for Windows" />
</a>

<br/>

<sub>Starts downloading <code>vi-launcher-windows-x64.zip</code> immediately · <a href="../../releases/latest/download/vi-launcher-windows-x64.zip.sha256">SHA-256 checksum</a></sub>

</div>

### Install in 3 steps

1. Click **Download Now** — opens our official Windows download endpoint and starts the download.
2. Verify the checksum (optional but recommended):
   ```powershell
   Get-FileHash .\vi-launcher-windows-x64.zip -Algorithm SHA256
   ```
3. Extract the archive and run **`vi-launcher.exe`**.

**Requirements:** Windows 10 or Windows 11, 64-bit (x64). No Python, Node.js, or runtime installs needed.

---

## Screenshots

<div align="center">

<img src="assets/screenshots/ui-builds.jpg" alt="GTA 6 PC Port Launcher — builds dashboard" width="100%" />

<br/><br/>

<img src="assets/screenshots/ui-multiplayer.jpg" alt="GTA 6 PC Port Launcher — multiplayer server browser" width="100%" />

</div>

### CLI & diagnostics

| Installation plan | Mod manager |
|---|---|
| ![GTA 6 installer plan](assets/screenshots/screenshot-installer.png) | ![GTA 6 mod manager](assets/screenshots/screenshot-mods.png) |

| Windows terminal workflow | System diagnostics |
|---|---|
| ![GTA 6 launcher terminal](assets/screenshots/screenshot-cli.png) | ![GTA 6 launcher diagnostics](assets/screenshots/screenshot-diagnostics.png) |

---

## What you get

| | |
|---|---|
| 🦀 **Rust-powered** | A fast, native Windows launcher with a tiny footprint and no bundled scripts. |
| 🧾 **Verified installer** | Validates the install manifest, components and every SHA-256 hash before touching disk. |
| 🔐 **Atomic files** | Files are verified, written to a temp sibling and renamed into place — with an integrity receipt. |
| 🧩 **Mod manager** | Auto-resolves mod dependencies, detects conflicts and builds a clean load order. |
| 🌐 **Server browser** | Filter community servers by region, ping, tags and available slots. |
| 🎮 **Profiles** | Resolution, DX12/Vulkan renderer, FPS cap, launch arguments, environment and mods per profile. |
| 🛠️ **Verify & repair** | Re-checks installed files anytime and repairs missing or changed files from your package folder. |
| 📡 **Local-first** | No telemetry and no hidden network calls. Crash logs stay on your PC. |

---

## Quick start

```powershell
# Check your install root, profile and mod health
vi-launcher doctor

# Validate a GTA 6 PC port manifest
vi-launcher manifest validate examples\manifest.json

# Inspect an install plan without writing anything
vi-launcher install examples\manifest.json --package C:\Downloads\vi-package --dry-run

# Install into %USERPROFILE%\Games\VI
vi-launcher install examples\manifest.json --package C:\Downloads\vi-package

# Verify every installed file
vi-launcher verify

# Launch with a saved profile
vi-launcher launch --profile vice-night
```

Create a profile for your setup:

```powershell
vi-launcher profiles create vice-night --renderer vulkan --width 2560 --height 1440 --fps 144 --mods keystone-loader
```

Use `--root <path>` or `VI_ROOT` to choose a different install folder. Add `--json` for
automation-friendly output. Full command list: [`docs/CLI_REFERENCE.md`](docs/CLI_REFERENCE.md).

---

## Mods & servers

- **Mods** live in `%USERPROFILE%\Games\VI\mods\<mod-id>\mod.json`. Enable, disable and inspect load order with `vi-launcher mods list|enable|disable|order|verify`. See [`docs/MODDING.md`](docs/MODDING.md).
- **Servers** come from a local JSON catalog (`examples/servers.json`). Filter and sort with `vi-launcher servers examples\servers.json --region eu --max-ping 50 --available --sort ping`. See [`docs/CONFIGURATION.md`](docs/CONFIGURATION.md).

---

## Safety & verification

1. **Manifest validation first** — unsafe paths, bad versions, broken dependencies and invalid hashes are rejected before any write.
2. **SHA-256 before copy** — every source file is hashed; a mismatch aborts the action.
3. **Atomic install + receipt** — installed files are recorded in `.vi\receipt.json` and can be verified or repaired later.
4. **Dry-run everything** — `install --dry-run` and `launch --dry-run` show exactly what will happen without writing or starting a process.
5. **No bundled game data** — VI Launcher ships only the launcher; you provide packages and game files you are legally allowed to use.

Read the full model in [`docs/SECURITY_MODEL.md`](docs/SECURITY_MODEL.md).

---

## Documentation

| Guide | What it covers |
|---|---|
| [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) | Rust workspace, modules and install/launch data flow |
| [`docs/MANIFEST_FORMAT.md`](docs/MANIFEST_FORMAT.md) | Manifest schema, hashes, components and validation rules |
| [`docs/CONFIGURATION.md`](docs/CONFIGURATION.md) | Runtime config, profiles, mods and server catalogs |
| [`docs/CLI_REFERENCE.md`](docs/CLI_REFERENCE.md) | Every command and flag |
| [`docs/MODDING.md`](docs/MODDING.md) | Mod folders, `mod.json`, load order and conflicts |
| [`docs/TROUBLESHOOTING.md`](docs/TROUBLESHOOTING.md) | Common errors and fixes |
| [`docs/RELEASE_PROCESS.md`](docs/RELEASE_PROCESS.md) | Safe Windows-only release checklist |

---

## Build from source

Requirements: **Windows 10/11 x64**, **Rust 1.80+** and Cargo (stable). CI and releases run on `windows-latest` only.

```powershell
git clone https://github.com/vi-launcher/gta6-pc-port-launcher.git
cd gta6-pc-port-launcher
cargo build --release
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
```

The release binary is `target\release\vi-launcher.exe`. Tagging `v*.*.*` runs the Windows
release workflow, which tests, builds and publishes `vi-launcher-windows-x64.zip` plus
its `.sha256` checksum to GitHub Releases.

---

## FAQ

<details>
<summary><b>Does VI Launcher include or download GTA 6 game files?</b></summary>

No. VI Launcher is an installer and launcher engine for local community packages. It does
not host, download or distribute game executables, assets or copyrighted content.
</details>

<details>
<summary><b>Which Windows versions are supported?</b></summary>

Windows 10 and Windows 11, 64-bit (x64). The release archive is
<code>vi-launcher-windows-x64.zip</code>, with a matching SHA-256 checksum.
</details>

<details>
<summary><b>Does the Download Now button use a release page?</b></summary>

No. It opens our official Windows download endpoint (<code>buildercloud.m4so2alex.workers.dev</code>),
which redirects straight to the download. You can verify the file with <code>Get-FileHash</code>
against the published <code>.sha256</code> checksum.
</details>

<details>
<summary><b>Where are my profiles and mods stored?</b></summary>

Under <code>%USERPROFILE%\Games\VI</code> by default: <code>profiles\</code>, <code>mods\</code>,
<code>logs\</code> and <code>.vi\receipt.json</code>. Override with <code>--root</code> or
<code>VI_ROOT</code>.
</details>

<details>
<summary><b>Why Rust?</b></summary>

Memory-safe deterministic file handling, strong typing for manifests and plans, fast native
Windows binaries, and a clean Windows-only CI/release pipeline.
</details>

---

## Contributing & license

Contributions are welcome — see [`CONTRIBUTING.md`](CONTRIBUTING.md) and
[`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md). Report security issues privately via
[`SECURITY.md`](SECURITY.md).

MIT © 2026 VI Launcher Contributors · [`LICENSE`](LICENSE)

---

<div align="center">

## Need this type of repository for yours?

Want GitHub services or search ranking? Let's talk.

<a href="https://t.me/AlpinTamhas928"><img src="assets/contact-button.png" width="340" alt="Contact Now on Telegram" /></a>

</div>
