# Modding guide

VI Launcher expects each mod to live in its own folder:

```text
<root>/mods/
└── keystone-loader/
    ├── mod.json
    └── keystone.dll
```

## `mod.json`

```json
{
  "id": "keystone-loader",
  "name": "Keystone Bridge",
  "version": "1.4.2",
  "author": "VI Launcher Contributors",
  "description": "Core mod bridge.",
  "requires": [],
  "conflicts": [],
  "files": ["keystone.dll"],
  "priority": 100
}
```

Validation:

- `id` is a slug and must match the installed record
- `version` is valid semver
- `requires` / `conflicts` reference valid ids
- `files` are portable relative paths (no traversal)
- lists must not contain self-dependency (cycles are detected at resolution)

## Load order

1. Enabled mods are read from `mods/.state.json` (written by `mods enable/disable`).
2. Profile `mods` list overrides the default enabled set when launching with a profile.
3. Transitive dependencies are automatically included.
4. Dependencies always load before dependents; ties are alphabetical by id.
5. Cycles and conflicts abort resolution with a typed error.

## Commands

```powershell
vi-launcher mods list
vi-launcher mods enable vice-weather
vi-launcher mods order
vi-launcher mods verify
```

At launch, the resolved ids are exported as `VI_MODS` (comma separated) and
`VI_MOD_DIR` points at the mods directory. VI Launcher does not execute mod code
itself; the runtime/mod bridge consumes the environment contract.
