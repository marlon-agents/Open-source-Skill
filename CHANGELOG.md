# Changelog

All notable changes to **OpenSkill Store** are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.0] - 2026-11-30

### Added
- **100% Rust Workspace Architecture:**
  - `crates/openskill-core`: shared domain models, 5-factor scoring, filtering/sorting engine, and injection-safe `.sh`/`.ps1` stack CLI exporter.
  - `crates/openskill-web`: pure Rust → WebAssembly (`wasm-bindgen`) product landing page (`web/index.html`) and Top 150 storefront (`web/store.html`).
  - `src-tauri`: native **Tauri 2.0** desktop app with offline-first embedded catalog, 1-click GitHub zipball skill installer, multi-agent target sync (`~/.openskill/skills`, `~/.gemini/config/skills`, `~/.claude/skills`, `~/.agents/skills`), and built-in **Rust Security Scanner** (Zip-Slip protection, binary & dangerous script detection, deterministic SHA-256 manifest hashing).
- **Top 150 Security-Audited Catalog (Schema v2.0.0):**
  - Expanded catalog from Top 50 to **Top 150** across all 8 categories via `scripts/fetch-top150.mjs`.
  - Introduced **Gate 6 (Security & Supply-Chain Hygiene)** and the **5-Factor Composite Score** (`Stars 25%`, `Forks 15%`, `Contributions 25%`, `Trust 15%`, `Security 20%`) with `VERIFIED` (85+), `AUDITED` (70+), and `STANDARD` (55+) tiers.
- **Product Landing Page & Media Suite:**
  - Dedicated Rust/WASM landing page with live Top 150 telemetry, Top 6 showcase, 5-factor & 6-gate security overview, Desktop showcase, and deep links into `store.html`.
  - Automated Playwright + FFmpeg media pipeline (`scripts/capture-media.py`) generating desktop/mobile screenshots, GitHub Social Preview (`1280x640`), showcase MP4 video, and animated README GIF.
- **GitHub Governance & Release Automation:**
  - Added `CONTRIBUTING.md`, `CONTRIBUTING.pt-BR.md`, `SECURITY.md`, `CODE_OF_CONDUCT.md`, `NOTICE`, `docs/RELEASING.md`, issue/PR templates, Dependabot, and cross-platform Tauri release workflow (`.github/workflows/release.yml`).

### Changed
- Migrated web frontend from vanilla JS (`web/src/*.js`) to 100% Rust/WASM (`crates/openskill-web`).
- Marked generated JSON snapshots and WASM glue in `.gitattributes` as `linguist-generated=true`.

## [0.1.0] - 2026-11-30

### Added
- Initial OpenSkill Store release featuring the curated Top 50 AI Agent Skill repositories, 5-gate curation pipeline (`scripts/fetch-top50.mjs`), Organic Dark + Lime web storefront, My Stack export, and GitHub Pages deployment.
