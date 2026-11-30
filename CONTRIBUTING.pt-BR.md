# Contribuindo com o OpenSkill Store

🇺🇸 [English](CONTRIBUTING.md) · 🇧🇷 **Português (BR)**

Obrigado por ajudar a construir o catálogo mais transparente e auditado de **AI Agent Skills** open-source do GitHub.

## Formas de Contribuir

1. **Indicar um Repositório de Skill Open-Source:** Abra uma issue usando o template [Skill Nomination](https://github.com/marlonferreira1800-hue/Open-source-Skill/issues/new?template=skill_nomination.yml). Todo candidato precisa passar pelas **6 Barreiras de Curadoria e Segurança** definidas em [`data/curation-policy.json`](data/curation-policy.json).
2. **Melhorar o Core Rust, o Frontend WASM, a Landing Page ou o App Desktop Tauri:** Envie Pull Requests objetivos acompanhados de testes unitários.
3. **Reportar Bugs ou Problemas de Segurança:** Siga [`SECURITY.md`](SECURITY.md) para vulnerabilidades, ou abra um [Bug Report](https://github.com/marlonferreira1800-hue/Open-source-Skill/issues/new?template=bug_report.yml).

## Ambiente Local

Pré-requisitos:
- **Rust** (stable + target `wasm32-unknown-unknown`)
- **Node.js** (`20.19+` ou `22+`)
- **`wasm-bindgen-cli`** na versão exata fixada no [`Cargo.toml`](Cargo.toml) (`0.2.130`)
- [Pré-requisitos do Tauri 2.0](https://v2.tauri.app/start/prerequisites/) (para compilar o app desktop)

```bash
rustup target add wasm32-unknown-unknown
npm install
npm run build        # Compila Rust WASM (openskill-web) + bundle Vite multipágina
npm run dev          # Sobe servidor local em http://localhost:1421
npm run tauri:dev    # Executa o app desktop 100% Rust (Tauri 2.0)
```

## Validação Antes do PR

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
npm run build
```

## Diretrizes de Pull Request

- Mantenha PRs enxutos, focados e fáceis de revisar.
- Use [Conventional Commits](https://www.conventionalcommits.org/) (`feat:`, `fix:`, `docs:`, `chore:`, `security:`).
- Nunca versione tokens, artefatos de build (`dist/`, `target/`, `web/pkg/`) ou métricas sintéticas.
- Respeite o [Código de Conduta](CODE_OF_CONDUCT.md).
