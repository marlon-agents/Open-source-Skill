# Architecture — OpenSkill Store (v2.0 · 100% Rust Web WASM + Tauri 2.0 Desktop)

**OpenSkill Store** is a 100% Rust monorepo that powers both a zero-JS **WebAssembly Landing Page & Top 150 Storefront** (deployed to GitHub Pages) and a native **Tauri 2.0 Desktop App** with an offline-first catalog, built-in Rust security scanner, and 1-click multi-agent skill installer.

## System Overview

```text
┌────────────────────────────────────────┐      Schema v2.0.0 Snapshots       ┌────────────────────────────────────────┐
│   Curation Pipeline (scripts/)         │  ───────────────────────────────▶  │           Data Layer (data/)           │
│   fetch-top150.mjs (GraphQL + REST)    │                                    │  curation-policy.json (6 gates, v2)    │
│   ├── 429 candidates evaluated         │                                    │  categories.json (8 categories)        │
│   ├── 6 Hard Curation & Security Gates │                                    │  curated.json (Top 150 summary)        │
│   ├── 5-Factor Score (25/15/25/15/20)  │                                    │  catalog-seed.json (Top 150 full)      │
│   └── Writes docs/CATALOG_AUDIT.md     │                                    └──────────────┬──────────────┬──────────┘
└────────────────────────────────────────┘                                                   │              │
                                                                           include_str!      │              │ copy-assets.mjs / dev middleware
                                                                                             ▼              ▼
┌──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┐
│                                        Rust Workspace (Cargo.toml)                                                   │
│                                                                                                                      │
│  ┌────────────────────────────────────┐   shared   ┌────────────────────────────────────┐                            │
│  │     crates/openskill-core          │ ◀───────── │     crates/openskill-web (WASM)    │                            │
│  │  • models.rs (Catalog + IPC types) │            │  • lib.rs (boot_landing/boot_store)│                            │
│  │  • scoring.rs (5-factor + filter)  │            │  • api.rs (HTTP + Tauri IPC bridge)│                            │
│  │  • stack.rs (.sh / .ps1 exporter)  │            │  • dom.rs (esc, safe_url, format)  │                            │
│  └─────────────────▲──────────────────┘            │  • landing/mod.rs (web/index.html) │                            │
│                    │ shared                        │  • store/* (web/store.html)        │                            │
│  ┌─────────────────┴──────────────────┐            └──────────────────┬─────────────────┘                            │
│  │       src-tauri (Desktop App)      │ ◀───── Tauri 2.0 IPC ─────────┘                                              │
│  │  • catalog.rs (embedded + search)  │        window.__TAURI_INTERNALS__                                            │
│  │  • security.rs (Zip-Slip, SHA-256) │        + "install-progress" events                                           │
│  │  • installer.rs (4 agent targets)  │                                                                              │
│  │  • commands.rs (12 IPC commands)   │                                                                              │
│  └────────────────────────────────────┘                                                                              │
└──────────────────────────────────────────────────────────────────────────────────────────────────────────────────────┘
```

## Workspace Crates & Layers

### 1. Shared Rust Core (`crates/openskill-core`)
- **`models.rs`**: Canonical `serde` models shared across WASM and Desktop:
  - Catalog schema v2.0.0: `CatalogSeed`, `SkillEntry`, `Category`, `CurationPolicy`, `ScoringWeights`, `ScoreBreakdown`, `SecurityChecks`, `SecuritySummary`.
  - Desktop IPC contracts: `AppInfo`, `InstallTarget`, `InstalledSkill`, `SecurityScanReport`, `SecurityFinding`, `InstallProgressEvent`.
- **`scoring.rs`**: Pure Rust 5-factor composite scoring (`compute_composite_score`), tier classification (`VERIFIED >= 85`, `AUDITED >= 70`, `STANDARD`), category counting, and 8-way sorting + 3-tier security filtering (`filter_and_sort_skills`).
- **`stack.rs`**: Strict GitHub `owner/repo` slug validator (`is_valid_repo_slug`) preventing shell injection, plus `.sh` (`export_stack_sh`) and `.ps1` (`export_stack_ps1`) script generators.

### 2. 100% Rust WebAssembly Frontend (`crates/openskill-web` + `web/`)
- Compiled to `wasm32-unknown-unknown` and bound with pinned **`wasm-bindgen =0.2.130`** via [`scripts/build-wasm.mjs`](../scripts/build-wasm.mjs) into `web/pkg/`.
- **Multi-Page Architecture (`vite.config.ts`):**
  - `web/index.html` + `web/styles/landing.css` → calls `boot_landing()` (`crates/openskill-web/src/landing/mod.rs`) for the Product Landing Page with live Top 150 telemetry, Top 6 showcase, 5-Factor & 6-Gate Security overview, Desktop App showcase, and deep-linked categories.
  - `web/store.html` + `web/styles/store.css` → calls `boot_store()` (`crates/openskill-web/src/store/`) for the full Top 150 Storefront (`TOP 150 SKILLS`, `MY STACK (N)`, desktop-only `INSTALLED (N)`, deep links `?category=<slug>` & `?skill=<owner/repo>`, Security Tier filter, 8 sort modes, 5-bar Score Breakdown + 7-item Security Audit Checklist modal, and 6-Gate Methodology modal).
- **WASM Loader Resolution:** Both HTML shells resolve `./pkg/openskill_web.js` via `new URL('./pkg/openskill_web.js', document.baseURI).href` so root domains, GitHub Pages subpaths, and Tauri WebViews all load WASM cleanly.
- **Security & Dual-Mode Bridge (`api.rs`, `dom.rs`):** Escapes all untrusted GitHub strings (`esc()`), restricts external URLs (`safe_url()`), loads `./data/*.json` locally first with `raw.githubusercontent` fallback, and detects Tauri 2.0 (`window.__TAURI_INTERNALS__`) automatically to unlock Desktop IPC features.

### 3. Native Tauri 2.0 Desktop Backend (`src-tauri/`)
- **`catalog.rs`**: Embeds `data/catalog-seed.json`, `data/categories.json`, and `data/curation-policy.json` at compile time via `include_str!` for 100% offline startup, plus live GitHub search via `reqwest` (`rustls-tls`).
- **`security.rs`**: Local Rust Security Scanner run on every extracted skill staging directory — enforces Zip-Slip path traversal & symlink blocking, flags compiled binaries (`.exe`, `.dll`, `.msi`, `.so`, `.dylib`, `.bat`), scans scripts for dangerous remote-execution patterns (`curl/wget | sh/bash`, `Invoke-Expression`/`iex (`, `eval(atob`, `base64 -d | sh/bash`), and computes a deterministic SHA-256 manifest digest (`SecurityScanReport`).
- **`installer.rs`**: Pure-Rust zipball downloader (`codeload.github.com` + GitHub API fallback), safe staging extraction, security audit, `.openskill-meta.json` persistence, and atomic install into 4 selectable targets (`openskill`: `~/.openskill/skills`, `antigravity`: `~/.gemini/config/skills`, `claude`: `~/.claude/skills`, `agents`: `~/.agents/skills`), emitting `"install-progress"` events.
- **`commands.rs`**: Exposes 12 IPC commands (`get_app_info`, `get_catalog`, `get_categories`, `get_curation_policy`, `get_install_targets`, `list_installed_skills`, `install_skill`, `uninstall_skill`, `audit_installed_skill`, `open_skill_folder`, `open_external_url`, `search_github_skills`) under minimal Tauri 2 capability (`core:default`).

### 4. Data, Media & CI/CD Tooling (`scripts/` & `.github/workflows/`)
- `scripts/fetch-top150.mjs`: Live GitHub GraphQL/REST discovery, 6-gate evaluation, 5-factor ranking, and audit report generation.
- `scripts/build-wasm.mjs` & `scripts/copy-assets.mjs`: Compiles `openskill-web` to WASM and packages `dist/` (`assets/`, `data/`, `pkg/`, `index.html`, `store.html`, `social-preview.png`).
- `scripts/gen-icons.py`: Generates multi-size desktop icons (`icon.ico`, `icon.png`, `32x32.png`, `128x128.png`, `128x128@2x.png`) from `web/assets/icons/openskill-mark.svg`.
- `scripts/capture-media.py`: Automated Playwright + FFmpeg pipeline generating screenshots, `social-preview.png`, showcase MP4, and `demo.gif`.
- `.github/workflows/{ci.yml,pages.yml,release.yml}`: Automated Rust workspace tests, WASM/Vite build checks, Top 150 catalog schema validation, GitHub Pages deployment, and cross-platform Tauri 2.0 releases (Windows, Linux, macOS).
