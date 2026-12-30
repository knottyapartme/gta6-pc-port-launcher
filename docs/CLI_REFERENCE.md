# CLI reference

```text
vi-launcher [--root PATH] [--json] [-v] <command>
```

## Global flags

| Flag | Env | Description |
|---|---|---|
| `--root PATH` | `VI_ROOT` | Install root (default `~/Games/VI`). |
| `--json` | — | Machine-readable output where supported. |
| `-v`, `--verbose` | — | Increase diagnostic detail. |

## Commands

### `doctor`
```powershell
vi-launcher doctor [--manifest FILE]
```
Checks writable root, manifest validity, receipt checksums, mod graph, profiles and
entrypoint. Exits non-zero if any check fails.

### `install`
```powershell
vi-launcher install MANIFEST --package DIR [--component ID]... [--dry-run]
```
Validates manifest, selects components + dependencies, plans copies/verifications and
applies atomically unless `--dry-run`.

### `verify`
```powershell
vi-launcher verify
```
Re-hashes files listed in `.vi/receipt.json`. Exits non-zero on missing/mismatched files.

### `repair`
```powershell
vi-launcher repair MANIFEST --package DIR [--dry-run]
```
Rebuilds a plan using the component selection recorded in the receipt.

### `launch`
```powershell
vi-launcher launch [--manifest FILE] [--profile NAME] [--dry-run]
```
Builds executable path, profile args, env and mod load order. Without `--dry-run`,
spawns detached from stdio and prints the child PID.

### `profiles`
```powershell
vi-launcher profiles list
vi-launcher profiles show NAME
vi-launcher profiles create NAME [--renderer auto|dx12|vulkan] [--width N --height N] [--fps N] [--mods ID]...
vi-launcher profiles delete NAME
```

### `mods`
```powershell
vi-launcher mods list
vi-launcher mods order
vi-launcher mods enable ID
vi-launcher mods disable ID
vi-launcher mods verify
```

### `manifest`
```powershell
vi-launcher manifest validate FILE
vi-launcher manifest show FILE
```

### `servers`
```powershell
vi-launcher servers FILE [--query Q] [--region R] [--max-ping MS] [--available] [--sort players|ping|name|capacity] [--limit N]
```

### `version`
Prints `vi-launcher` and `vi-core` versions (or JSON with `--json`).
