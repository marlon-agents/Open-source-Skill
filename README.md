<div align="center">

<img src="web/assets/icons/openskill-wordmark.svg" alt="OPENSKILL" height="52">

# OpenSkill Store (Open-Source Skill)

🇺🇸 **English** · 🇧🇷 [Português (BR)](README.pt-BR.md)

[![CI](https://github.com/marlonferreira1800-hue/Open-source-Skill/actions/workflows/ci.yml/badge.svg)](https://github.com/marlonferreira1800-hue/Open-source-Skill/actions/workflows/ci.yml)
[![Pages](https://github.com/marlonferreira1800-hue/Open-source-Skill/actions/workflows/pages.yml/badge.svg)](https://github.com/marlonferreira1800-hue/Open-source-Skill/actions/workflows/pages.yml)
[![Release](https://img.shields.io/github/v/release/marlonferreira1800-hue/Open-source-Skill?label=desktop%20release)](https://github.com/marlonferreira1800-hue/Open-source-Skill/releases)
[![Rust WASM + Tauri 2.0](https://img.shields.io/badge/100%25%20Rust-WASM%20%2B%20Tauri%202.0-a3e635.svg)](docs/ARCHITECTURE.md)
[![Top 150 Audited](https://img.shields.io/badge/catalog-Top%20150%20Skills-a3e635.svg)](docs/CATALOG_AUDIT.md)
[![License: MIT](https://img.shields.io/badge/license-MIT-a3e635.svg)](LICENSE)

**The 100% Rust open-source store for the Top 150 security-audited AI Agent Skill repositories on GitHub.**  
Discover, audit, compare, and install `SKILL.md` packs and agent skill registries for **Claude Code, Codex, Gemini, Cursor, Antigravity, and MCP** — built with **Rust → WebAssembly (`openskill-web`)** on the web and **Tauri 2.0 (`openskill-store`)** on desktop.

[**Live Landing Page**](https://marlonferreira1800-hue.github.io/Open-source-Skill/) · [**Open Top 150 Web Store**](https://marlonferreira1800-hue.github.io/Open-source-Skill/store.html) · [**Desktop Releases**](https://github.com/marlonferreira1800-hue/Open-source-Skill/releases) · [**Catalog Audit**](docs/CATALOG_AUDIT.md) · [**Architecture**](docs/ARCHITECTURE.md) · [**Security Policy**](SECURITY.md)

</div>

---

## Demo

![OpenSkill Store Walkthrough Demo](docs/media/demo.gif)

**Full 1440×900 30fps Showcase Video:** [`docs/media/openskill-store-showcase.mp4`](docs/media/openskill-store-showcase.mp4) · **Social Preview:** [`docs/media/social-preview.png`](docs/media/social-preview.png)

---

## Why OpenSkill Store?

- **Top 150 security-audited skills from live GitHub data:** [`scripts/fetch-top150.mjs`](scripts/fetch-top150.mjs) evaluated **429 candidates** via GitHub GraphQL & REST APIs, passed **235** through all **6 Hard Curation & Security Gates** (**194 rejected**), and ranked the **Top 150** repositories across all **8 categories** — totaling **5.30M+ stars**, **582K+ forks**, and **11,320 contributors** (scores **97.3 → 55.0**).
- **Gate 6 Security & Supply-Chain Hygiene:** every skill receives an auditable Security Score (`0–100`, avg **86.8/100**) and tier badge — **76 `VERIFIED` (85+)**, **71 `AUDITED` (70–84)**, and **3 `STANDARD` (55–69)** — backed by a 7-item checklist (`OSI License`, `SECURITY.md`, `No Root Binaries`, `Inspectable Source`, `Active Maintenance`, `Tagged Releases`, `Established Owner`).
- **100% Rust Web (WASM) + Native Desktop (Tauri 2.0):** zero JavaScript application runtime. Both the product landing page (`web/index.html`) and Top 150 storefront (`web/store.html`) compile from Rust (`crates/openskill-web`) via `wasm-bindgen`, sharing domain models, filtering, sorting, and script export (`crates/openskill-core`) with the native desktop client (`src-tauri`).
- **Built-in Desktop Rust Security Scanner & 1-Click Installer:** the Tauri 2.0 app downloads GitHub zipballs into an isolated staging directory, blocks **Zip-Slip** path traversal & symlinks, flags compiled binaries (`.exe`, `.dll`, `.msi`, `.so`, `.dylib`, `.bat`), scans scripts for dangerous remote-execution patterns (`curl | sh`, `Invoke-Expression`, `eval(atob`), computes a deterministic **SHA-256 manifest digest**, and installs atomically into selectable agent targets (`~/.openskill/skills`, `~/.gemini/config/skills`, `~/.claude/skills`, `~/.agents/skills`).
- **Zero-rate-limit startup + My Stack export:** instant offline-first catalog loading from [`data/catalog-seed.json`](data/catalog-seed.json), live GitHub Search with optional personal token, persistent `MY STACK (N)`, and 1-click `.sh` / `.ps1` `npx skills add` script export.

---

## Screenshots

Real captures rendered from the compiled 100% Rust/WASM production bundle ([`docs/screenshots/`](docs/screenshots/)).

| Landing Page Hero & Live Top 150 Telemetry | 5-Factor Ranking & 6-Gate Security Architecture |
| :---: | :---: |
| ![Landing Page Hero](docs/screenshots/01-landing-hero.png) | ![Security & Desktop Section](docs/screenshots/02-landing-security-desktop.png) |

| Top 150 Storefront & Security Tier Filters | Skill Detail Modal & 7-Item Security Audit Checklist |
| :---: | :---: |
| ![Top 150 Storefront](docs/screenshots/03-store-top150.png) | ![Skill Detail Modal](docs/screenshots/04-skill-detail-security.png) |

| 5-Factor & 6-Gate Methodology Modal | Responsive Mobile Storefront (`390px`) |
| :---: | :---: |
| ![Methodology Modal](docs/screenshots/05-methodology-gates.png) | ![Mobile Responsive View](docs/screenshots/06-mobile-responsive.png) |

---

## Top 10 Snapshot (Schema v2.0.0 Live Audit)

Full 150-repository ranking and gate rejection ledger live in [`docs/CATALOG_AUDIT.md`](docs/CATALOG_AUDIT.md).

| Rank | Repository | Category | Composite | Security | Stars | Forks | Contribs | License |
| ---: | :--- | :--- | ---: | :--- | ---: | ---: | ---: | :--- |
| `#001` | [`morluto/rea`](https://github.com/morluto/rea) | Coding & Dev | **97.3** | `VERIFIED` (100) | 484,659 | 117,517 | 485 | `MIT` |
| `#002` | [`Graphify-Labs/graphify`](https://github.com/Graphify-Labs/graphify) | Coding & Dev | **94.8** | `VERIFIED` (100) | 155,401 | 14,968 | 450 | `Apache-2.0` |
| `#003` | [`affaan-m/ECC`](https://github.com/affaan-m/ECC) | Coding & Dev | **94.3** | `VERIFIED` (85) | 313,567 | 46,033 | 547 | `MIT` |
| `#004` | [`career-ops-hq/career-ops`](https://github.com/career-ops-hq/career-ops) | Productivity & Browser | **93.2** | `VERIFIED` (100) | 85,753 | 15,663 | 717 | `MIT` |
| `#005` | [`nextlevelbuilder/ui-ux-pro-max-skill`](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill) | Design & Frontend | **93.0** | `VERIFIED` (100) | 156,331 | 16,484 | 131 | `MIT` |
| `#006` | [`thedotmack/claude-mem`](https://github.com/thedotmack/claude-mem) | Agents & Orchestration | **92.5** | `VERIFIED` (100) | 120,871 | 10,526 | 420 | `Apache-2.0` |
| `#007` | [`heygen-com/hyperframes`](https://github.com/heygen-com/hyperframes) | Design & Frontend | **90.3** | `VERIFIED` (100) | 93,303 | 8,726 | 158 | `Apache-2.0` |
| `#008` | [`nexu-io/open-design`](https://github.com/nexu-io/open-design) | Design & Frontend | **89.5** | `AUDITED` (80) | 110,384 | 12,448 | 456 | `Apache-2.0` |
| `#009` | [`obra/superpowers`](https://github.com/obra/superpowers) | Coding & Dev | **88.3** | `AUDITED` (80) | 330,671 | 29,472 | 44 | `MIT` |
| `#010` | [`mvanhorn/last30days-skill`](https://github.com/mvanhorn/last30days-skill) | Data & AI | **87.7** | `VERIFIED` (100) | 78,129 | 7,027 | 198 | `MIT` |

---

## 5-Factor Scoring & 6-Gate Security Methodology

Governed by [`data/curation-policy.json`](data/curation-policy.json) (v2):

- **Weighted Composite Formula (0–100):**
  - **Stars (`25%`)** — log-scaled adoption (`stargazers_count`)
  - **Forks (`15%`)** — log-scaled derivation & reuse (`forks_count`)
  - **Contributions & Activity (`25%`)** — contributor breadth + push recency + community engagement
  - **Trust & Provenance (`15%`)** — repository maturity, non-fork integrity, documentation & governance
  - **Security Hygiene (`20%`)** — Gate 6 supply-chain audit (`VERIFIED >= 85`, `AUDITED 70–84`, `STANDARD 55–69`)
- **6 Hard Gates:** (1) Popularity & Adoption, (2) Open-Source License & Integrity, (3) Active Maintenance & Contribution Health, (4) Skill Ecosystem Relevance, (5) Trust & Provenance, and (6) **Security & Supply-Chain Hygiene (`security_score >= 55`)**.
- **Category Distribution (all 8 populated):** `Agents & Orchestration` (32) · `Design & Frontend` (26) · `Coding & Dev` (23) · `Security & Audit` (18) · `Docs & Content` (16) · `Productivity & Browser` (15) · `Data & AI` (11) · `DevOps & Cloud` (9).

---

## Repository Structure

```text
Open-source-Skill/
├── .github/
│   ├── ISSUE_TEMPLATE/             # Bug report, skill nomination & config templates
│   ├── workflows/                  # ci.yml, pages.yml, release.yml (Windows/macOS/Linux)
│   ├── PULL_REQUEST_TEMPLATE.md
│   └── dependabot.yml              # Automated Cargo, npm & GitHub Actions updates
├── crates/
│   ├── openskill-core/             # Shared Rust models, 5-factor scoring, filter/sort & stack CLI export
│   └── openskill-web/              # 100% Rust -> WASM Landing Page (landing/) & Top 150 Storefront (store/)
├── src-tauri/                      # 100% Rust Tauri 2.0 Desktop App (catalog, security scanner, installer, IPC)
├── data/
│   ├── categories.json             # 8 official skill categories
│   ├── curation-policy.json        # 6-gate curation & security policy (v2)
│   ├── curated.json                # Ranked Top 150 summary
│   └── catalog-seed.json           # Full Top 150 snapshot (schema 2.0.0)
├── docs/
│   ├── ARCHITECTURE.md             # Full Rust/WASM + Tauri 2.0 architecture
│   ├── CATALOG_AUDIT.md            # Automated Top 150 audit & gate rejection report
│   ├── RELEASING.md                # Release & installer publishing guide
│   ├── media/                      # showcase MP4, demo.gif, demo-cover.png, social-preview.png
│   └── screenshots/                # 6 desktop & mobile UI screenshots
├── scripts/
│   ├── build-wasm.mjs              # Compiles openskill-web (wasm32) + runs wasm-bindgen
│   ├── copy-assets.mjs             # Copies assets, data/*.json & web/pkg into dist/
│   ├── fetch-top150.mjs            # Live GitHub GraphQL/REST Top 150 curation pipeline
│   ├── gen-icons.py                # Generates desktop icons into src-tauri/icons/
│   └── capture-media.py            # Playwright + FFmpeg screenshot & showcase video generator
├── web/
│   ├── assets/icons/               # OPENSKILL SVG brand marks & default skill icons
│   ├── styles/                     # landing.css & store.css (Organic Dark + Lime #a3e635)
│   ├── index.html                  # Landing page HTML shell (boots WASM boot_landing)
│   └── store.html                  # Storefront HTML shell (boots WASM boot_store)
├── Cargo.toml                      # Rust workspace root (pinned wasm-bindgen =0.2.130)
├── package.json
├── vite.config.ts                  # Multi-page Vite build + local /data & /pkg dev middleware
└── LICENSE                         # MIT
```

---

## Running Locally

Prerequisites: **Rust** (stable + `wasm32-unknown-unknown`), **Node.js** (`20.19+` or `22+`), **`wasm-bindgen-cli` `0.2.130`**, and [Tauri 2.0 prerequisites](https://v2.tauri.app/start/prerequisites/) for desktop builds.

```bash
rustup target add wasm32-unknown-unknown
npm install
npm run build          # Compiles Rust WASM + Vite multi-page dist/
npm run dev            # Local dev server on http://localhost:1421
npm run preview        # Preview production bundle on http://localhost:4173
npm run tauri:dev      # Launch native 100% Rust Tauri 2.0 desktop app
npm run tauri:build    # Build native desktop installers
```

### Tests & Catalog Refresh

```bash
cargo test --workspace                 # Unit tests for openskill-core & src-tauri security/catalog
npm run catalog:update                 # Re-run scripts/fetch-top150.mjs (requires GITHUB_TOKEN or gh auth)
```

---

## Documentation, Security & Community

- Architecture: [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md)
- Releasing Guide: [`docs/RELEASING.md`](docs/RELEASING.md)
- Security Policy: [`SECURITY.md`](SECURITY.md)
- Contributing: [`CONTRIBUTING.md`](CONTRIBUTING.md) · [Português (BR)](CONTRIBUTING.pt-BR.md)
- Changelog: [`CHANGELOG.md`](CHANGELOG.md) · Code of Conduct: [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md) · License: [MIT](LICENSE)
