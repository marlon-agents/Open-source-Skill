# Contributing to OpenSkill Store

🇺🇸 **English** · 🇧🇷 [Português (BR)](CONTRIBUTING.pt-BR.md)

Thank you for helping make **OpenSkill Store** the most transparent, security-audited catalog of open-source AI Agent Skills.

## Ways to Contribute

1. **Nominate an Open-Source AI Skill Repository:** Open a [Skill Nomination issue](https://github.com/marlonferreira1800-hue/Open-source-Skill/issues/new?template=skill_nomination.yml). Every candidate must pass all **6 Hard Curation & Security Gates** in [`data/curation-policy.json`](data/curation-policy.json).
2. **Improve the Rust Core, WASM Storefront, Landing Page, or Tauri Desktop App:** Submit focused Pull Requests with unit tests.
3. **Report Security Findings or Bugs:** Use [`SECURITY.md`](SECURITY.md) for vulnerabilities, or the [Bug Report template](https://github.com/marlonferreira1800-hue/Open-source-Skill/issues/new?template=bug_report.yml) for defects.

## Local Development Setup

Prerequisites:
- **Rust** (stable toolchain + `wasm32-unknown-unknown` target)
- **Node.js** (`20.19+` or `22+`)
- **`wasm-bindgen-cli`** matching the pinned version in [`Cargo.toml`](Cargo.toml) (`0.2.130`)
- [Tauri 2.0 system prerequisites](https://v2.tauri.app/start/prerequisites/) (for desktop builds)

```bash
rustup target add wasm32-unknown-unknown
npm install
npm run build        # Builds Rust WASM (openskill-web) + Vite multi-page bundle
npm run dev          # Starts local dev server on http://localhost:1421
npm run tauri:dev    # Launches the 100% Rust Tauri 2.0 desktop app
```

## Verification Before Opening a PR

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
npm run build
```

## Pull Request Guidelines

- Keep PRs small, focused, and well-scoped.
- Follow [Conventional Commits](https://www.conventionalcommits.org/) (`feat:`, `fix:`, `docs:`, `chore:`, `security:`).
- Never commit secrets, tokens, build artifacts (`dist/`, `target/`, `web/pkg/`), or fabricated metrics.
- Follow the [Code of Conduct](CODE_OF_CONDUCT.md).
