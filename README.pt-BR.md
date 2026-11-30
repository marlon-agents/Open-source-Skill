<div align="center">

<img src="web/assets/icons/openskill-wordmark.svg" alt="OPENSKILL" height="52">

# OpenSkill Store (Open-Source Skill)

🇺🇸 [English](README.md) · 🇧🇷 **Português (BR)**

[![CI](https://github.com/marlonferreira1800-hue/Open-source-Skill/actions/workflows/ci.yml/badge.svg)](https://github.com/marlonferreira1800-hue/Open-source-Skill/actions/workflows/ci.yml)
[![Pages](https://github.com/marlonferreira1800-hue/Open-source-Skill/actions/workflows/pages.yml/badge.svg)](https://github.com/marlonferreira1800-hue/Open-source-Skill/actions/workflows/pages.yml)
[![Release](https://img.shields.io/github/v/release/marlonferreira1800-hue/Open-source-Skill?label=release%20desktop)](https://github.com/marlonferreira1800-hue/Open-source-Skill/releases)
[![100% Rust WASM + Tauri 2.0](https://img.shields.io/badge/100%25%20Rust-WASM%20%2B%20Tauri%202.0-a3e635.svg)](docs/ARCHITECTURE.md)
[![Top 150 Auditado](https://img.shields.io/badge/cat%C3%A1logo-Top%20150%20Skills-a3e635.svg)](docs/CATALOG_AUDIT.md)
[![Licença: MIT](https://img.shields.io/badge/license-MIT-a3e635.svg)](LICENSE)

**A loja open-source 100% em Rust com os Top 150 repositórios auditados de AI Agent Skills do GitHub.**  
Descubra, audite, compare e instale pacotes `SKILL.md` e registros de skills para **Claude Code, Codex, Gemini, Cursor, Antigravity e MCP** — construída com **Rust → WebAssembly (`openskill-web`)** na web e **Tauri 2.0 (`openskill-store`)** no desktop.

[**Landing Page ao Vivo**](https://marlonferreira1800-hue.github.io/Open-source-Skill/) · [**Abrir Loja Top 150**](https://marlonferreira1800-hue.github.io/Open-source-Skill/store.html) · [**Releases Desktop**](https://github.com/marlonferreira1800-hue/Open-source-Skill/releases) · [**Auditoria do Catálogo**](docs/CATALOG_AUDIT.md) · [**Arquitetura**](docs/ARCHITECTURE.md) · [**Política de Segurança**](SECURITY.md)

</div>

---

## Demo

![Demo do OpenSkill Store](docs/media/demo.gif)

**Vídeo Showcase Completo (1440×900 · 30fps):** [`docs/media/openskill-store-showcase.mp4`](docs/media/openskill-store-showcase.mp4) · **Social Preview:** [`docs/media/social-preview.png`](docs/media/social-preview.png)

---

## Por que o OpenSkill Store?

- **Top 150 skills auditadas com dados reais do GitHub:** [`scripts/fetch-top150.mjs`](scripts/fetch-top150.mjs) avaliou **429 candidatos** via GitHub GraphQL e REST APIs, aprovou **235** em todas as **6 Barreiras de Curadoria e Segurança** (**194 rejeitados**) e ranqueou os **Top 150** repositórios nas **8 categorias** — somando **5,30M+ estrelas**, **582K+ forks** e **11.320 contribuidores** (scores **97,3 → 55,0**).
- **Barreira 6 de Segurança e Cadeia de Suprimentos:** cada skill recebe um Score de Segurança auditável (`0–100`, média **86,8/100**) e selo de tier — **76 `VERIFIED` (85+)**, **71 `AUDITED` (70–84)** e **3 `STANDARD` (55–69)** — com checklist de 7 itens (`OSI License`, `SECURITY.md`, `No Root Binaries`, `Inspectable Source`, `Active Maintenance`, `Tagged Releases`, `Established Owner`).
- **100% Rust na Web (WASM) + Desktop Nativo (Tauri 2.0):** zero lógica de aplicação em JavaScript. Tanto a landing page (`web/index.html`) quanto a loja Top 150 (`web/store.html`) compilam de Rust (`crates/openskill-web`) via `wasm-bindgen`, compartilhando modelos, filtros, ordenação e exportação de scripts (`crates/openskill-core`) com o app desktop nativo (`src-tauri`).
- **Scanner de Segurança em Rust & Instalador 1-Clique no Desktop:** o app Tauri 2.0 baixa zipballs do GitHub em diretório temporário isolado, bloqueia ataques **Zip-Slip** e symlinks, sinaliza binários compilados (`.exe`, `.dll`, `.msi`, `.so`, `.dylib`, `.bat`), varre scripts em busca de padrões perigosos (`curl | sh`, `Invoke-Expression`, `eval(atob`), gera hash determinístico **SHA-256 do manifesto** e instala atomicamente nos alvos escolhidos (`~/.openskill/skills`, `~/.gemini/config/skills`, `~/.claude/skills`, `~/.agents/skills`).
- **Inicialização instantânea + My Stack:** catálogo offline-first via [`data/catalog-seed.json`](data/catalog-seed.json), busca ao vivo no GitHub com token opcional, aba persistente `MY STACK (N)` e exportação em 1 clique de scripts `.sh` / `.ps1` com `npx skills add`.

---

## Screenshots

Capturas reais do bundle de produção 100% Rust/WASM ([`docs/screenshots/`](docs/screenshots/)).

| Landing Page Hero & Telemetria Top 150 | Ranking 5 Fatores & 6 Barreiras de Segurança |
| :---: | :---: |
| ![Landing Page Hero](docs/screenshots/01-landing-hero.png) | ![Segurança e Desktop](docs/screenshots/02-landing-security-desktop.png) |

| Loja Top 150 & Filtros por Tier de Segurança | Modal de Detalhes & Checklist de Segurança (7 Itens) |
| :---: | :---: |
| ![Loja Top 150](docs/screenshots/03-store-top150.png) | ![Detalhes da Skill](docs/screenshots/04-skill-detail-security.png) |

| Modal de Metodologia (5 Fatores & 6 Barreiras) | Visualização Mobile Responsiva (`390px`) |
| :---: | :---: |
| ![Metodologia](docs/screenshots/05-methodology-gates.png) | ![Versão Mobile](docs/screenshots/06-mobile-responsive.png) |

---

## Snapshot do Top 10 (Auditoria Real v2.0.0)

O ranking completo dos 150 repositórios e o resumo das rejeições estão em [`docs/CATALOG_AUDIT.md`](docs/CATALOG_AUDIT.md).

| Pos. | Repositório | Categoria | Composto | Segurança | Estrelas | Forks | Contribs | Licença |
| ---: | :--- | :--- | ---: | :--- | ---: | ---: | ---: | :--- |
| `#001` | [`morluto/rea`](https://github.com/morluto/rea) | Coding & Dev | **97.3** | `VERIFIED` (100) | 484.659 | 117.517 | 485 | `MIT` |
| `#002` | [`Graphify-Labs/graphify`](https://github.com/Graphify-Labs/graphify) | Coding & Dev | **94.8** | `VERIFIED` (100) | 155.401 | 14.968 | 450 | `Apache-2.0` |
| `#003` | [`affaan-m/ECC`](https://github.com/affaan-m/ECC) | Coding & Dev | **94.3** | `VERIFIED` (85) | 313.567 | 46.033 | 547 | `MIT` |
| `#004` | [`career-ops-hq/career-ops`](https://github.com/career-ops-hq/career-ops) | Productivity & Browser | **93.2** | `VERIFIED` (100) | 85.753 | 15.663 | 717 | `MIT` |
| `#005` | [`nextlevelbuilder/ui-ux-pro-max-skill`](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill) | Design & Frontend | **93.0** | `VERIFIED` (100) | 156.331 | 16.484 | 131 | `MIT` |
| `#006` | [`thedotmack/claude-mem`](https://github.com/thedotmack/claude-mem) | Agents & Orchestration | **92.5** | `VERIFIED` (100) | 120.871 | 10.526 | 420 | `Apache-2.0` |
| `#007` | [`heygen-com/hyperframes`](https://github.com/heygen-com/hyperframes) | Design & Frontend | **90.3** | `VERIFIED` (100) | 93.303 | 8.726 | 158 | `Apache-2.0` |
| `#008` | [`nexu-io/open-design`](https://github.com/nexu-io/open-design) | Design & Frontend | **89.5** | `AUDITED` (80) | 110.384 | 12.448 | 456 | `Apache-2.0` |
| `#009` | [`obra/superpowers`](https://github.com/obra/superpowers) | Coding & Dev | **88.3** | `AUDITED` (80) | 330.671 | 29.472 | 44 | `MIT` |
| `#010` | [`mvanhorn/last30days-skill`](https://github.com/mvanhorn/last30days-skill) | Data & AI | **87.7** | `VERIFIED` (100) | 78.129 | 7.027 | 198 | `MIT` |

---

## Metodologia de 5 Fatores e 6 Barreiras de Segurança

Definida em [`data/curation-policy.json`](data/curation-policy.json) (v2):

- **Fórmula Ponderada (0–100):** **Estrelas (`25%`)**, **Forks (`15%`)**, **Contribuições e Atividade (`25%`)**, **Confiança e Proveniência (`15%`)** e **Higiene de Segurança (`20%`)**.
- **6 Barreiras Obrigatórias:** (1) Popularidade & Adoção, (2) Licença Open-Source & Integridade, (3) Manutenção Ativa & Saúde de Contribuições, (4) Relevância no Ecossistema de Skills, (5) Confiança & Proveniência e (6) **Segurança & Cadeia de Suprimentos (`security_score >= 55`)**.
- **Distribuição por Categoria (todas as 8 preenchidas):** `Agents & Orchestration` (32) · `Design & Frontend` (26) · `Coding & Dev` (23) · `Security & Audit` (18) · `Docs & Content` (16) · `Productivity & Browser` (15) · `Data & AI` (11) · `DevOps & Cloud` (9).

---

## Executando Localmente

Pré-requisitos: **Rust** (stable + `wasm32-unknown-unknown`), **Node.js** (`20.19+` ou `22+`), **`wasm-bindgen-cli` `0.2.130`** e [pré-requisitos do Tauri 2.0](https://v2.tauri.app/start/prerequisites/) para builds desktop.

```bash
rustup target add wasm32-unknown-unknown
npm install
npm run build          # Compila Rust WASM + bundle Vite multipágina em dist/
npm run dev            # Servidor local em http://localhost:1421
npm run preview        # Prévia de produção em http://localhost:4173
npm run tauri:dev      # Executa o app desktop nativo 100% Rust (Tauri 2.0)
npm run tauri:build    # Gera instaladores desktop
```

### Testes e Atualização do Catálogo

```bash
cargo test --workspace                 # Testes unitários do openskill-core e src-tauri
npm run catalog:update                 # Reexecuta scripts/fetch-top150.mjs (requer GITHUB_TOKEN ou gh auth)
```

---

## Documentação, Segurança e Comunidade

- Arquitetura Técnica: [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md)
- Guia de Releases: [`docs/RELEASING.md`](docs/RELEASING.md)
- Política de Segurança: [`SECURITY.md`](SECURITY.md)
- Contribuindo: [`CONTRIBUTING.pt-BR.md`](CONTRIBUTING.pt-BR.md) · [English](CONTRIBUTING.md)
- Changelog: [`CHANGELOG.md`](CHANGELOG.md) · Código de Conduta: [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md) · Licença: [MIT](LICENSE)
