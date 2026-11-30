<div align="center">

<img src="web/assets/icons/openskill-wordmark.svg" alt="OPENSKILL" height="52">

# Open-Source Skill Store (OpenSkill)

🇺🇸 [English](README.md) · 🇧🇷 **Português (BR)**

[![CI](https://github.com/marlonferreira1800-hue/Open-source-Skill/actions/workflows/ci.yml/badge.svg)](https://github.com/marlonferreira1800-hue/Open-source-Skill/actions/workflows/ci.yml)
[![Pages](https://github.com/marlonferreira1800-hue/Open-source-Skill/actions/workflows/pages.yml/badge.svg)](https://github.com/marlonferreira1800-hue/Open-source-Skill/actions/workflows/pages.yml)
[![Licença: MIT](https://img.shields.io/badge/license-MIT-a3e635.svg)](LICENSE)
[![Top 50 Curado](https://img.shields.io/badge/cat%C3%A1logo-Top%2050%20Skills-a3e635.svg)](docs/CATALOG_AUDIT.md)

**Loja open-source curada com os Top 50 repositórios de AI Agent Skills do GitHub.**  
Descubra, compare, audite e instale pacotes `SKILL.md` e registros de skills para Claude Code, Codex, Gemini, Cursor, Antigravity e fluxos MCP — com métricas reais da API do GitHub e um ranking ponderado transparente em 5 barreiras.

[**Loja Web ao Vivo (GitHub Pages)**](https://marlonferreira1800-hue.github.io/Open-source-Skill/) · [**Relatório de Auditoria**](docs/CATALOG_AUDIT.md) · [**Arquitetura Técnica**](docs/ARCHITECTURE.md)

</div>

---

## Por que o OpenSkill?

- **Top 50 ranqueado com dados reais do GitHub:** [`scripts/fetch-top50.mjs`](scripts/fetch-top50.mjs) avaliou **364 candidatos**, aprovou **273** nas 5 barreiras de curadoria (**91 rejeitados**) e selecionou os **Top 50** repositórios de skills open-source — somando **4,22M+ estrelas**, **476K+ forks** e **7.733 contribuidores** (scores de **98,0 → 72,9**).
- **Score composto transparente (0–100):** cada repositório expõe o `score_breakdown` completo em 4 pilares — **Estrelas (30%)**, **Forks (20%)**, **Contribuições e Atividade (30%)** e **Confiança e Qualidade de Skill (20%)** — definidos em [`data/curation-policy.json`](data/curation-policy.json).
- **Carregamento instantâneo sem gastar rate limit + busca ao vivo:** carrega primeiro os snapshots locais [`data/catalog-seed.json`](data/catalog-seed.json) e [`data/categories.json`](data/categories.json) (com fallback para `raw.githubusercontent`), além de busca ao vivo no GitHub (pressionando `Enter` na busca) e suporte opcional a token pessoal do GitHub salvo em `localStorage`.
- **My Stack e exportação de script CLI:** salve skills favoritas na aba persistente `MY STACK (N)` e exporte um script pronto (`.sh` ou `.ps1`) com comandos `npx skills add` em um clique.
- **Inspecione antes de instalar:** o modal de detalhes exibe barras visuais de **Score Breakdown**, agentes compatíveis, flags de segurança/curadoria e comandos copiáveis (`npx skills add`, `git clone` e instalação manual em `.claude/skills`, `.gemini/skills` e `.agents/skills`).
- **Frontend estático seguro e leve:** Vite + JavaScript vanilla modular sem frameworks pesados, com sanitização estrita contra XSS (`esc()`) para metadados externos do GitHub e validação de URLs (`safeUrl()`).

## Snapshot do Top 10 (Auditoria Real)

A lista completa dos 50 repositórios e o resumo das rejeições por barreira estão em [`docs/CATALOG_AUDIT.md`](docs/CATALOG_AUDIT.md).

| Posição | Repositório | Categoria | Score | Estrelas | Forks | Contribs | Licença |
| ---: | :--- | :--- | ---: | ---: | ---: | ---: | :--- |
| `#01` | [`affaan-m/ECC`](https://github.com/affaan-m/ECC) | Coding & Dev | **98.0** | 313.532 | 46.030 | 547 | `MIT` |
| `#02` | [`morluto/rea`](https://github.com/morluto/rea) | Coding & Dev | **97.4** | 484.615 | 117.508 | 485 | `MIT` |
| `#03` | [`Graphify-Labs/graphify`](https://github.com/Graphify-Labs/graphify) | Coding & Dev | **92.8** | 155.382 | 14.967 | 450 | `Apache-2.0` |
| `#04` | [`nextlevelbuilder/ui-ux-pro-max-skill`](https://github.com/nextlevelbuilder/ui-ux-pro-max-skill) | Design & Frontend | **91.8** | 156.318 | 16.481 | 131 | `MIT` |
| `#05` | [`thedotmack/claude-mem`](https://github.com/thedotmack/claude-mem) | Agents & Orchestration | **91.5** | 120.859 | 10.525 | 420 | `Apache-2.0` |
| `#06` | [`nexu-io/open-design`](https://github.com/nexu-io/open-design) | Design & Frontend | **90.4** | 110.376 | 12.448 | 456 | `Apache-2.0` |
| `#07` | [`heygen-com/hyperframes`](https://github.com/heygen-com/hyperframes) | Design & Frontend | **88.9** | 93.280 | 8.725 | 158 | `Apache-2.0` |
| `#08` | [`sickn33/agentic-awesome-skills`](https://github.com/sickn33/agentic-awesome-skills) | Agents & Orchestration | **86.8** | 50.608 | 7.338 | 558 | `MIT` |
| `#09` | [`DietrichGebert/ponytail`](https://github.com/DietrichGebert/ponytail) | Coding & Dev | **86.7** | 202.174 | 11.539 | 133 | `MIT` |
| `#10` | [`addyosmani/agent-skills`](https://github.com/addyosmani/agent-skills) | Coding & Dev | **86.6** | 121.576 | 12.648 | 107 | `MIT` |

## Metodologia de Curadoria (5 Barreiras) e Pontuação

Documentada em [`data/curation-policy.json`](data/curation-policy.json):

1. **Barreira 1 — Popularidade e Maturidade:** `>= 200` estrelas, `>= 10` forks, idade do repositório `>= 30` dias e conta do autor `>= 90` dias.
2. **Barreira 2 — Manutenção Ativa e Comunidade:** não-fork, não-arquivado, não-desabilitado, push nos últimos `240` dias e `>= 1` contribuidor.
3. **Barreira 3 — Higiene de Licença e Segurança:** licença OSI/aprovada (ou organização canônica verificada) e zero indicadores de malware, bypass ou spam.
4. **Barreira 4 — Estrutura de Skill Verificada:** árvore Git contendo `SKILL.md`, diretórios `skills/`, manifestos (`.claude-plugin`, `skills.json`) ou CLI/registro verificado de skills.
5. **Barreira 5 — Ranking Composto e Diversidade:** score `0–100` com limite máximo de `14` repositórios por categoria:
   - **Estrelas (30%):** escala logarítmica de `stargazers_count`
   - **Forks (20%):** escala logarítmica de `forks_count`
   - **Contribuições e Atividade (30%):** contribuidores em escala log (45 pts) + commits nos últimos 90 dias (25 pts) + recência do último push (20 pts) + engajamento em watchers/issues (10 pts)
   - **Confiança e Qualidade de Skill (20%):** licença OSI/aprovada (25 pts) + estrutura `SKILL.md`/manifesto verificada (30 pts) + maturidade do repositório (20 pts) + `SECURITY.md`, governança e documentação (25 pts)

### Distribuição por Categoria (8 Categorias Oficiais)

`Agents & Orchestration` (13) · `Coding & Dev` (11) · `Design & Frontend` (8) · `Data & AI` (5) · `Docs & Content` (5) · `Productivity & Browser` (5) · `Security & Audit` (3) · `DevOps & Cloud` (0 no snapshot Top 50 atual, suportada na taxonomia e busca ao vivo).

## Executando Localmente

Pré-requisitos: **Node.js** `20.19+` ou `22+`.

```bash
npm install
npm run dev            # Sobe o servidor Vite em http://localhost:1421 (servindo /data/*.json localmente)
npm run build          # Gera o build em dist/ e copia assets e data/*.json
npm run preview        # Visualiza o bundle de produção em http://localhost:4173
```

### Atualizando o Catálogo Top 50

Requer um token do GitHub via variável `GITHUB_TOKEN` ou sessão autenticada do `gh` CLI:

```bash
npm run catalog:update
```

O script [`scripts/fetch-top50.mjs`](scripts/fetch-top50.mjs) reavalia os candidatos na API do GitHub e atualiza `data/curated.json`, `data/catalog-seed.json` e `docs/CATALOG_AUDIT.md`.

## Documentação e Licença

- Arquitetura técnica: [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md)
- Auditoria completa do Top 50: [`docs/CATALOG_AUDIT.md`](docs/CATALOG_AUDIT.md)
- Licença: [MIT](LICENSE)
