# Configuration & profiles

## Install root

Default: `~/Games/VI` — override with `--root <path>` or `VI_ROOT`.

```text
<root>/
├── vi-launcher.json          # RuntimeConfig
├── manifest.json             # Active package manifest (used by launch/doctor)
├── .vi/
│   ├── receipt.json          # Integrity receipt
│   └── cache/
├── profiles/
│   └── <name>.json
├── mods/
│   ├── .state.json           # Enabled mod ids
│   └── <mod-id>/mod.json
└── logs/
```

## RuntimeConfig — `vi-launcher.json`

```json
{
  "default_profile": "vice-night",
  "language": "en-US",
  "check_updates": true,
  "mods_enabled": true,
  "local_crash_logs": true,
  "extra_mod_path": null
}
```

Validation rules: `default_profile` is a slug, language tag 2–16 ASCII chars, optional
`extra_mod_path` non-empty if present.

## Profile

```json
{
  "name": "vice-night",
  "resolution": { "width": 2560, "height": 1440 },
  "renderer": "vulkan",
  "language": "en-US",
  "fullscreen": true,
  "vsync": true,
  "fps_limit": 144,
  "args": ["--skip-intro"],
  "env": { "VI_STREAMING": "high" },
  "mods": ["keystone-loader", "vice-weather"]
}
```

| Field | Constraints |
|---|---|
| `name` | slug (matches file name) |
| `resolution` | width 320–16384, height 240–16384 |
| `renderer` | `auto`, `dx12`, `vulkan` |
| `language` | 2–16 chars |
| `fps_limit` | optional, 30–1000 |
| `env` keys | ASCII alphanumeric + `_` |
| `mods` | optional mod ids; resolved with dependencies |

`Profile::to_args()` emits deterministic flags:

```text
--resolution=2560x1440 --renderer=vulkan --lang=en-US --fullscreen=true --vsync=true --fps-limit=144 ...
```

Commands:

```powershell
vi-launcher profiles create vice-night --renderer vulkan --width 2560 --height 1440 --fps 144
vi-launcher profiles list
vi-launcher profiles show vice-night
vi-launcher profiles delete vice-night
```
