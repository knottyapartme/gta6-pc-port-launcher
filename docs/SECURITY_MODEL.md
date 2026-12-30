# Security & integrity model

VI Launcher treats community packages as untrusted input and enforces a strict boundary
between metadata, files on disk and process execution.

## Guarantees

1. **Path confinement.** Every manifest/mod/profile path is validated as a portable
   relative path (`validate_relative_path`) and joined to the install root with
   `InstallPaths::safe_join`. Absolute paths, drive prefixes, `..`, NUL bytes and
   backslashes are rejected.
2. **Hash verification before copy.** `apply_plan` hashes each source file with streaming
   SHA-256 and aborts on mismatch before creating the destination file.
3. **Atomic destination writes.** Files are copied to a temp sibling and renamed into place.
4. **Receipt-based verification.** `verify` reads `.vi/receipt.json` and re-hashes every
   recorded file; package files are not trusted during verification.
5. **Repair from receipt selection.** `repair` rebuilds only the component set recorded
   in the receipt, preventing silent component expansion.
6. **No execution except `launch`.** `install`, `verify`, `repair`, `doctor`, `manifest`,
   `mods`, `profiles` and `servers` never spawn package executables.
7. **Dry-run prevents launch.** `launch --dry-run` prints the computed command without
   calling `Command::spawn`.
8. **No network calls in the engine.** Server catalogs are local JSON; no telemetry.

## Threat notes

- Manifest metadata (`author`, `homepage`, `tags`) is informational and not trusted for
  authorization.
- Mod ids, dependency edges and conflicts are validated; missing deps, cycles and conflicts
  fail resolution.
- Environment keys in profiles are restricted to `[A-Za-z0-9_]`.
- Profile names and mod ids are slugs; profile files cannot escape `profiles/`.
- `executable` is recorded in the manifest and receipt for Windows launch handling.
- Game files themselves are supplied by the user; VI Launcher does not bundle or fetch
  copyrighted content and contains no DRM circumvention logic.

## Reporting

Please report suspected vulnerabilities privately — see [`../SECURITY.md`](../SECURITY.md).
