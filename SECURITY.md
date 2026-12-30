# Security policy

## Supported versions

| Version | Supported |
|---|---|
| 1.x | ✅ |

## Reporting a vulnerability

Please **do not** open a public issue for security problems. Report privately via
GitHub's [Security Advisories](https://docs.github.com/code-security/security-advisories)
for this repository, including:

- affected version/commit
- reproduction steps or a minimal manifest/profile
- impact assessment (path escape, hash bypass, launch injection, etc.)

We aim to acknowledge reports within 72 hours and provide a remediation plan within
7 days.

## Scope

In scope: path traversal in manifests/mods/profiles, checksum/verification bypasses,
receipt manipulation, argument/environment injection in launch spec building, unsafe
archive/file handling, and CLI output injection.

Out of scope: game files or third-party community packages themselves, issues in
Rockstar Games / publisher software, and social engineering.
