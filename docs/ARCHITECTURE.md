# Architecture — Open-Source Skill Store (OpenSkill)

**OpenSkill** is a static-first web store for discovering, auditing, and installing the **Top 50 Open-Source AI Agent Skill Repositories** on GitHub. It pairs an offline-reproducible Node.js curation pipeline (`scripts/fetch-top50.mjs`) with a zero-framework Vite + modular vanilla JavaScript frontend (`web/`) deployed to GitHub Pages.

## System Overview

```text
┌─────────────────────────────────────┐         Static JSON Snapshots         ┌───────────────────────────────────────┐
│   Curation Pipeline (scripts/)      │  ──────────────────────────────────▶  │         Data Layer (data/)            │
│                                     │                                       │                                       │
│  fetch-top50.mjs (GitHub REST API)  │                                       │  curation-policy.json (5 gates, v1)   │
│  ├── Discovery queries + flagships  │                                       │  categories.json (8 categories)       │
│  ├── 5-Gate security & skill checks │                                       │  curated.json (Top 50 summary)        │
│  ├── Composite scoring (30/20/30/20)│                                       │  catalog-seed.json (Top 50 full)      │
│  └── Generates CATALOG_AUDIT.md     │                                       └───────────────────┬───────────────────┘
└─────────────────────────────────────┘                                                           │
                                                                                                  │ dev middleware / copy-assets.mjs
                                                                                                  ▼
┌─────────────────────────────────────┐         Live Search / Refresh         ┌───────────────────────────────────────┐
│       GitHub Public REST API        │  ◀──────────────────────────────────  │      Static Web App (web/ -> dist/)   │
│  /search/repositories & /repos/*    │         (optional user token)         │                                       │
│                                     │                                       │  main.js (event delegation & init)    │
└─────────────────────────────────────┘                                       │  ├── api/client.js (local -> raw)     │
                                                                              │  ├── state/store.js (filters, stack)  │
                                                                              │  ├── ui/render.js (cards, modals)     │
                                                                              │  ├── utils/format.js (esc, safeUrl)   │
                                                                              │  └── styles/style.css (Organic Dark)  │
                                                                              └───────────────────────────────────────┘
```

## Layers

### 1. Data & Curation Pipeline (`data/` & `scripts/`)
- **`data/curation-policy.json`**: Versioned (v1) source of truth for the 5 curation gates, thresholds (`min_stars: 200`, `min_forks: 10`, `min_repo_age_days: 30`, `min_owner_age_days: 90`, `max_inactive_push_days: 240`, `max_per_category: 14`), OSI/approved license allowlists, skill manifest patterns (`SKILL.md`, `.claude-plugin/marketplace.json`, `skills.json`, etc.), blocklists, and composite weights (`stars: 0.30`, `forks: 0.20`, `contributions: 0.30`, `trust: 0.20`).
- **`scripts/fetch-top50.mjs`**: Node.js ESM script authenticated via `GITHUB_TOKEN` or `gh auth token`. Discovers skill repositories across GitHub search queries and known flagship ecosystems, inspects live repo metrics (stars, forks, watchers, open issues, contributors, 90-day commit velocity, push recency) and Git trees for verified skill structure, enforces the 5 gates, ranks the Top 50, and writes `data/curated.json`, `data/catalog-seed.json`, and `docs/CATALOG_AUDIT.md`.
- **`data/categories.json`**: Canonical taxonomy of 8 skill categories (`Coding & Dev`, `Agents & Orchestration`, `Design & Frontend`, `Data & AI`, `Docs & Content`, `Productivity & Browser`, `Security & Audit`, `DevOps & Cloud`).
- **`data/catalog-seed.json`**: Self-contained snapshot of all 50 ranked repositories (`repo`, `metrics`, `skill`, `rank`, `category`, `skill_score`, `trust_score`, `score_breakdown`, `security_flags`, `warnings`) enabling instant, zero-rate-limit page loads.

### 2. Build & Asset Pipeline (`vite.config.ts` & `scripts/copy-assets.mjs`)
- **`vite.config.ts`**: Configures Vite with `root: web/`, `base: './'` (relative asset paths for GitHub Pages subpaths), `outDir: dist/`, dev server on port `1421`, preview server on port `4173`, and a lightweight `openskill-local-data` dev middleware that serves `data/*.json` safely at `/data/<name>.json` during `npm run dev`.
- **`scripts/copy-assets.mjs`**: Post-build step (`npm run build`) that copies `web/assets/` into `dist/assets/` (SVG brand marks + default skill icons) and `data/*.json` into `dist/data/` so static previews and GitHub Pages resolve `./data/catalog-seed.json` and `./data/categories.json` locally.

### 3. Modular Web Frontend (`web/`)
- **`web/index.html`**: Semantic two-row header (`OPENSKILL | TOP 50 AGENT SKILLS STORE`), controls toolbar (`TOP 50 SKILLS` / `MY STACK (N)`, Refresh, `EXPORT STACK`, 7-option Sort dropdown, Search input, Grid/List toggle), category pills, sidebar drawer, Skill Detail modal, and Methodology modal.
- **`web/src/api/client.js`**: Fetches `./data/catalog-seed.json` and `./data/categories.json` locally first, falling back to `raw.githubusercontent.com` if unavailable. Supports on-demand live GitHub Search and optional authenticated requests using a user-supplied token stored in `localStorage`.
- **`web/src/state/store.js`**: Holds in-memory catalog items, active tab (`skills` vs `stack`), category filter, search query, sort order (`rank`, `stars`, `forks`, `contributions`, `trust`, `recent`, `name_asc`), view mode (`grid`/`list`), and persistent `MY STACK` selections in `localStorage`.
- **`web/src/ui/render.js`**: Renders ranked skill cards (`#01..#50`), 4-cell metric strips (`Stars`, `Forks`, `Contributors`, `Score /100`), category counts, Skill Detail modal with Score Breakdown progress bars and copyable CLI/git/manual install snippets, Methodology modal, and `.sh`/`.ps1` multi-repo stack export.
- **`web/src/utils/format.js`**: Centralizes XSS defense (`esc()` for all untrusted GitHub strings, `safeUrl()` allowing only `http:`/`https:` URLs) and number/date formatting.
- **`web/src/styles/style.css`**: Implements the Organic Dark + Lime aesthetic (`#0a0d0b` canvas, `#121612` surface, `#1a201a` hover, `#252b25` hairline borders, `#a3e635` lime accent, `#ffffff` contrast CTA, Space Grotesk + Inter + JetBrains Mono) with responsive mobile layout down to `390px`.

### 4. CI/CD Automation (`.github/workflows/`)
- **`ci.yml`**: Runs on pushes and pull requests to `main`:
  1. `frontend`: `npm ci`, `npm run build`, and verifies `dist/index.html`, `dist/data/catalog-seed.json`, `dist/data/categories.json`, and `dist/assets/icons/openskill-mark.svg`.
  2. `catalog-check`: validates syntax of `scripts/copy-assets.mjs` and `scripts/fetch-top50.mjs`, and asserts 50 unique, non-fork, non-archived repositories ranked `1..50` across `data/curated.json` and `data/catalog-seed.json`.
- **`pages.yml`**: Builds `dist/` on pushes to `main` (or manual dispatch) and publishes to GitHub Pages via `actions/upload-pages-artifact@v3` and `actions/deploy-pages@v4`.
