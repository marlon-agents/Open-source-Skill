# Releasing OpenSkill Store

## Release Process

1. Bump the version consistently across:
   - `Cargo.toml` → `[workspace.package].version`
   - `package.json` → `"version"`
   - `src-tauri/tauri.conf.json` → `"version"`
2. Update [`CHANGELOG.md`](../CHANGELOG.md) with the new version section and release date.
3. Verify locally before tagging:
   ```bash
   cargo test --workspace
   cargo check -p openskill-store
   npm run build
   ```
4. Commit and push to `main` (ensure `CI` and `Deploy Web (GitHub Pages)` pass).
5. Create and push a version tag:
   ```bash
   git tag v0.2.0
   git push origin v0.2.0
   ```
6. [`.github/workflows/release.yml`](../.github/workflows/release.yml) compiles the 100% Rust WASM frontend and native **Tauri 2.0** desktop installers across Windows (`.msi`/`.exe`), Linux (`.AppImage`/`.deb`), and macOS (`.dmg` Apple Silicon & Intel) and publishes the GitHub Release automatically.

## Distribution Channels

| Channel | URL | Trigger |
| --- | --- | --- |
| Web Storefront & Landing Page | `https://marlonferreira1800-hue.github.io/Open-source-Skill/` | Push to `main` (`pages.yml`) |
| Desktop Installers (Tauri 2.0) | `https://github.com/marlonferreira1800-hue/Open-source-Skill/releases` | Git tag `v*` (`release.yml`) |
