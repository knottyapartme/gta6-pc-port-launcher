# Manifest format

Schema version: **1** · Parsed and validated by `Manifest::from_file` / `Manifest::parse_str`.

## Top-level fields

| Field | Type | Required | Notes |
|---|---|---|---|
| `schema` | integer | yes | Must be `1`. |
| `id` | string | yes | ASCII alphanumeric plus `-`, `_`, `.`. |
| `name` | string | yes | Human-readable package name. |
| `version` | semver | yes | Package semver (`1.0.0`). |
| `channel` | string | no | Free-form label such as `stable`, `beta`. |
| `game_version` | string | yes | Target game build label. |
| `target` | string | yes | Platform target (`windows-x64`). |
| `entrypoint` | path | yes | Must appear in `files`. |
| `components` | array | no | Component graph. |
| `files` | array | no | File table with hashes and sizes. |
| `metadata` | object | no | `author`, `homepage`, `license`, `tags`. |

## Component

```json
{
  "id": "render",
  "name": "Vice Renderer",
  "version": "1.0.0",
  "kind": "runtime",
  "description": "DX12 / Vulkan shader pipeline",
  "requires": ["core"],
  "files": ["shaders/vice.slang"],
  "optional": false,
  "enabled_by_default": true
}
```

- `id` is a slug (letters/digits/`-`/`_`), unique.
- `requires` must reference known components and must be acyclic.
- `optional: true` components are excluded from defaults unless `enabled_by_default` is set.
- Requesting any component automatically pulls in its transitive dependencies.

## File entry

```json
{
  "path": "shaders/vice.slang",
  "sha256": "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc",
  "size": 184320,
  "component": "render",
  "executable": false
}
```

- `path` must be relative, use `/`, contain no `..`, NUL, drive prefix or backslash.
- `sha256` must be exactly 64 hexadecimal characters.
- Duplicate paths are rejected.
- `component` (if set) must reference a declared component.
- Files without a `component` are always included.

## Validation errors

`ViError` variants surface specific causes: `UnsupportedSchema`, `Version`, `UnsafePath`,
`UnknownComponent`, `DependencyCycle`, `Manifest(...)`.

## Example

See [`../examples/manifest.json`](../examples/manifest.json). Validate with:

```powershell
vi-launcher manifest validate examples/manifest.json
```
