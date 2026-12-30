# Troubleshooting

Run `vi-launcher doctor` first — it checks the root, manifest, receipt, mod graph,
profiles and entrypoint.

| Symptom | Likely cause | Fix |
|---|---|---|
| `unsafe path` | Manifest/mod path contains `..`, absolute path, backslash or NUL | Use portable relative forward-slash paths. |
| `unsupported manifest schema` | Manifest uses a newer/invalid schema | Use schema `1`; run `manifest validate`. |
| `dependency cycle detected` | Component or mod requires itself transitively | Remove the cycle from `requires`. |
| `checksum mismatch` | Package file changed/corrupt or wrong package directory | Re-extract package; confirm `--package` points to correct root; rerun `repair`. |
| `manifest ... is missing` | Not installed / wrong `--root` | Pass correct `--root` or install with `install`. |
| `entrypoint ... is not installed` | Core component skipped or manually deleted | `verify` then `repair` with the package directory. |
| `mod conflicts` | Two enabled mods declare conflict | Disable one with `vi-launcher mods disable ID`. |
| `launch --dry-run` prints no process | Expected — dry-run never spawns | Remove `--dry-run` to launch. |
| Release asset missing | Release workflow not run for tag | Push a `vX.Y.Z` tag and wait for the Release workflow. |

## Collecting a report

```powershell
vi-launcher doctor --json > doctor.json
vi-launcher verify --json > verify.json || true
vi-launcher --json version
```

Attach those outputs (never include private game files or tokens) to an issue.
