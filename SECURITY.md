# Security Policy

## Supported Versions

| Version | Supported |
| --- | --- |
| `0.2.x` (Rust WASM + Tauri 2.0 Desktop) | Yes |
| `0.1.x` (Legacy JS Web Store) | Security fixes only via upgrade to `0.2.x` |

## Security Architecture

OpenSkill Store enforces defense-in-depth at both catalog and local-install layers:

1. **6-Gate Catalog Security Audit (`data/curation-policy.json`):** Every repository in the Top 150 catalog is checked for OSI/approved license hygiene, `SECURITY.md` presence, zero compiled root binaries, inspectable source, active maintenance, tagged releases, and established ownership.
2. **Local Rust Security Scanner (`src-tauri/src/security.rs`):** Before installing any skill archive on desktop, the Rust installer extracts to an isolated staging directory, blocks Zip-Slip path traversal (`..`, absolute paths, symlinks), flags compiled binaries (`.exe`, `.dll`, `.msi`, `.so`, `.dylib`, `.bat`), scans scripts for dangerous remote-execution patterns (`curl | sh`, `wget | bash`, `Invoke-Expression`, `eval(atob`), and computes a deterministic **SHA-256 manifest digest**.
3. **XSS & Command Injection Prevention:** All external GitHub metadata rendered in Web/WASM is escaped strictly; stack export scripts validate `owner/repo` slugs (`is_valid_repo_slug`) before emitting shell/PowerShell commands; external links are restricted to `https://`.

## Reporting a Vulnerability

Please **do not** report security vulnerabilities or malicious skill repositories in public issues.

1. Use **GitHub Private Vulnerability Reporting** under the repository's **Security → Advisories → Report a vulnerability** tab.
2. Include the affected component (catalog repository, WASM storefront, or Tauri desktop installer), reproduction steps, and impact assessment.
3. We aim to acknowledge reports within **48 hours** and publish remediation or blocklist updates as quickly as possible.
