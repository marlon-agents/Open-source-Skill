<div align="center">

<img src="web/assets/icons/openskill-wordmark.svg" alt="OPENSKILL" height="52">

# Open-Source Skill Store (OpenSkill)

🇺🇸 **English** · 🇧🇷 [Português (BR)](README.pt-BR.md)

[![CI](https://github.com/marlonferreira1800-hue/Open-source-Skill/actions/workflows/ci.yml/badge.svg)](https://github.com/marlonferreira1800-hue/Open-source-Skill/actions/workflows/ci.yml)
[![Pages](https://github.com/marlonferreira1800-hue/Open-source-Skill/actions/workflows/pages.yml/badge.svg)](https://github.com/marlonferreira1800-hue/Open-source-Skill/actions/workflows/pages.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-a3e635.svg)](LICENSE)
[![Top 50 Curated](https://img.shields.io/badge/catalog-Top%2050%20Skills-a3e635.svg)](docs/CATALOG_AUDIT.md)

**A curated open-source store for the Top 50 AI Agent Skill repositories on GitHub.**  
Discover, compare, audit, and install `SKILL.md` packs and agent skill registries for Claude Code, Codex, Gemini, Cursor, Antigravity, and MCP workflows — powered by live GitHub metrics and a transparent 5-gate weighted ranking model.

[**Live Web Store (GitHub Pages)**](https://marlonferreira1800-hue.github.io/Open-source-Skill/) · [**Catalog Audit Report**](docs/CATALOG_AUDIT.md) · [**Technical Architecture**](docs/ARCHITECTURE.md)

</div>

---

## Why OpenSkill?

- **Top 50 ranked from real GitHub data:** [`scripts/fetch-top50.mjs`](scripts/fetch-top50.mjs) evaluated **364 candidates**, passed **273** through all 5 curation gates (**91 rejected**), and selected the **Top 50** open-source skill repositories totaling **4.22M+ stars**, **476K+ forks**, and **7,733 contributors** (scores **98.0 → 72.9**).
- **Transparent 4-pillar composite score (0–100):** every repository includes a full `score_breakdown` across **Stars (30%)**, **Forks (20%)**, **Contributions & Activity (30%)**, and **Trust & Skill Quality (20%)**, governed by [`data/curation-policy.json`](data/curation-policy.json).
- **Zero-rate-limit instant startup + live GitHub search:** loads the pre-built [`data/catalog-seed.json`](data/catalog-seed.json) and [`data/categories.json`](data/categories.json) locally first (with `raw.githubusercontent` fallback), while supporting live GitHub Search (`Enter` in search bar) and an optional personal GitHub token in `localStorage`.
- **My Stack & multi-repo CLI export:** bookmark skills into a persistent `MY STACK (N)` tab and export a ready-to-run shell (`.sh`) or PowerShell (`.ps1`) `npx skills add` install script in one click.
- **Inspect before you install:** every Skill Detail modal shows Score Breakdown bars, supported agent ecosystems, security/curation flags, and copyable `npx skills add`, `git clone`, and manual `.claude/skills` / `.gemini/skills` / `.agents/skills` commands.
- **Security-first static web client:** pure Vite + modular vanilla JavaScript with zero runtime framework bloat, strict HTML escaping (`esc()`) for all untrusted GitHub metadata, and URL validation (`safeUrl()`).

## Top 10 Snapshot (from Live Catalog Audit)

Full 50-repository breakdown and gate rejection ledger live in [`docs/CATALOG_AUDIT.md`](docs/CATALOG_AUDIT.md).

| Rank | Repository | Category | Score | Stars | Forks | Contribs | License |
| ---: | :--- | :--- | ---: | ---: | ---: | ---: | :--- |
| `#01` | [`affaan-m/ECC`](https://github.com/affaan-m/ECC) | Coding & Dev | **98.0** | 313,532 | 46,030 | 547 | `MIT` |
| `#02` | [`morluto/rea`](https://github.com/morluto/rea) | Coding & Dev | **97.4** | 484,615 | 117,508 | 485 | `MIT` |
| `#03` | [`Graphify-Labs/graphify`](https://github.com/Graphify-Labs/graphify) | Coding & Dev | **92.8** | 155,382 | 14,967 | 450 | `Apache-2.0` |
| `#04` | [`nextlevelbuilder/ui-ux-pro-max-skill`](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill) | Design & Frontend | **91.8** | 156,318 | 16,481 | 131 | `MIT` |
| `#05` | [`thedotmack/claude-mem`](https://github.com/thedotmack/claude-mem) | Agents & Orchestration | **91.5** | 120,859 | 10,525 | 420 | `Apache-2.0` |
| `#06` | [`nexu-io/open-design`](https://github.com/nexu-io/open-design) | Design & Frontend | **90.4** | 110,376 | 12,448 | 456 | `Apache-2.0` |
| `#07` | [`heygen-com/hyperframes`](https://github.com/heygen-com/hyperframes) | Design & Frontend | **88.9** | 93,280 | 8,725 | 158 | `Apache-2.0` |
| `#08` | [`sickn33/agentic-awesome-skills`](https://github.com/sickn33/agentic-awesome-skills) | Agents & Orchestration | **86.8** | 50,608 | 7,338 | 558 | `MIT` |
| `#09` | [`DietrichGebert/ponytail`](https://github.com/DietrichGebert/ponytail) | Coding & Dev | **86.7** | 202,174 | 11,539 | 133 | `MIT` |
| `#10` | [`addyosmani/agent-skills`](https://github.com/addyosmani/agent-skills) | Coding & Dev | **86.6** | 121,576 | 12,648 | 107 | `MIT` |

## 5-Gate Curation & Weighted Scoring Methodology

Defined in [`data/curation-policy.json`](data/curation-policy.json):

1. **Gate 1 — Popularity & Maturity:** `>= 200` stars, `>= 10` forks, repo age `>= 30` days, owner account age `>= 90` days.
2. **Gate 2 — Active Maintenance & Community:** non-fork, non-archived, non-disabled, pushed within `240` days, `>= 1` contributor.
3. **Gate 3 — Security & License Hygiene:** OSI/approved license (or verified canonical skill org), zero malware/bypass/spam indicators.
4. **Gate 4 — Verified AI Agent Skill Structure:** repository tree contains `SKILL.md`, `skills/` directories, agent skill manifests (`.claude-plugin`, `skills.json`), or verified skill CLI/registry.
5. **Gate 5 — Composite Ranking & Diversity:** weighted `0–100` score with a cap of `14` repositories per category:
   - **Stars (30%):** log-scaled `stargazers_count`
   - **Forks (20%):** log-scaled `forks_count`
   - **Contributions & Activity (30%):** log-scaled contributors (45 pts) + 90-day commit velocity (25 pts) + push recency (20 pts) + watchers/issues engagement (10 pts)
   - **Trust & Skill Quality (20%):** OSI/approved license (25 pts) + verified `SKILL.md`/manifest structure (30 pts) + repo age & non-fork maturity (20 pts) + `SECURITY.md`, org governance & docs (25 pts)

### Category Distribution (8 Official Categories)

`Agents & Orchestration` (13) · `Coding & Dev` (11) · `Design & Frontend` (8) · `Data & AI` (5) · `Docs & Content` (5) · `Productivity & Browser` (5) · `Security & Audit` (3) · `DevOps & Cloud` (0 in current Top 50, supported in taxonomy & live search).

## Repository Structure

```text
Open-source-Skill/
├── .github/
│   └── workflows/
│       ├── ci.yml                  # Frontend build + Top 50 catalog JSON & script integrity check
│       └── pages.yml               # Automatic GitHub Pages deployment from dist/
├── data/
│   ├── categories.json             # 8 official skill categories
│   ├── curation-policy.json        # 5-gate curation & weighted scoring policy (v1)
│   ├── curated.json                # Ranked Top 50 summary list
│   └── catalog-seed.json           # Full Top 50 snapshot with metrics, skill metadata & score breakdowns
├── docs/
│   ├── ARCHITECTURE.md             # Technical architecture & data flow
│   └── CATALOG_AUDIT.md            # Automated Top 50 audit & gate rejection report
├── scripts/
│   ├── copy-assets.mjs             # Copies web/assets/ and data/*.json into dist/
│   └── fetch-top50.mjs             # Live GitHub API discovery, 5-gate filtering & Top 50 ranking
├── web/
│   ├── assets/icons/               # OPENSKILL SVG brand marks & default skill icon fallbacks
│   ├── src/
│   │   ├── api/client.js           # Local ./data/*.json loader, raw fallback & live GitHub Search
│   │   ├── state/store.js          # Reactive state, filters, 7-way sorting & My Stack persistence
│   │   ├── styles/style.css        # Organic Dark + Lime (#a3e635) responsive UI theme
│   │   ├── ui/render.js            # XSS-safe cards, metric strips, detail & methodology modals
│   │   ├── utils/format.js         # HTML escaping (esc), safeUrl & metric formatters
│   │   └── main.js                 # App entrypoint & delegated event handlers
│   └── index.html                  # Semantic store layout
├── package.json
├── vite.config.ts
├── LICENSE
├── README.md
└── README.pt-BR.md
```

## Running Locally

Prerequisites: **Node.js** `20.19+` or `22+`.

```bash
npm install
npm run dev            # Start Vite dev server on http://localhost:1421 (with local /data/*.json)
npm run build          # Production build into dist/ + copy assets & data/*.json
npm run preview        # Preview production bundle on http://localhost:4173
```

### Refreshing the Top 50 Catalog

Requires a GitHub token via `GITHUB_TOKEN` env var or an authenticated `gh` CLI session:

```bash
npm run catalog:update
```

This re-runs [`scripts/fetch-top50.mjs`](scripts/fetch-top50.mjs), updating `data/curated.json`, `data/catalog-seed.json`, and `docs/CATALOG_AUDIT.md`.

## Documentation & License

- Technical Architecture: [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md)
- Full Top 50 Catalog Audit: [`docs/CATALOG_AUDIT.md`](docs/CATALOG_AUDIT.md)
- License: [MIT](LICENSE)
