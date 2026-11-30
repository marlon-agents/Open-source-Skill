// Copies static assets, catalog JSON files, and compiled Rust WASM bindings into dist/.
import { cpSync, existsSync, mkdirSync, readdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const distDir = resolve(root, 'dist');

// 1. Copy web/assets/** -> dist/assets/**
const assetsSrc = resolve(root, 'web/assets');
if (existsSync(assetsSrc)) {
  const assetsDest = resolve(distDir, 'assets');
  mkdirSync(assetsDest, { recursive: true });
  cpSync(assetsSrc, assetsDest, { recursive: true });
}

// 2. Copy data/*.json -> dist/data/*.json
const dataSrc = resolve(root, 'data');
const dataDest = resolve(distDir, 'data');
mkdirSync(dataDest, { recursive: true });

let copiedJson = 0;
if (existsSync(dataSrc)) {
  for (const entry of readdirSync(dataSrc, { withFileTypes: true })) {
    if (entry.isFile() && entry.name.endsWith('.json')) {
      cpSync(resolve(dataSrc, entry.name), resolve(dataDest, entry.name));
      copiedJson += 1;
    }
  }
}

// 3. Copy web/pkg/** -> dist/pkg/** (Rust/WASM runtime artifacts)
const pkgSrc = resolve(root, 'web/pkg');
let copiedPkg = 0;
if (existsSync(pkgSrc)) {
  const pkgDest = resolve(distDir, 'pkg');
  mkdirSync(pkgDest, { recursive: true });
  cpSync(pkgSrc, pkgDest, { recursive: true });
  copiedPkg = readdirSync(pkgSrc).length;
}

// 4. Copy docs/media/social-preview.png -> dist/assets/social-preview.png if present
const socialSrc = resolve(root, 'docs/media/social-preview.png');
if (existsSync(socialSrc)) {
  const assetsDest = resolve(distDir, 'assets');
  mkdirSync(assetsDest, { recursive: true });
  cpSync(socialSrc, resolve(assetsDest, 'social-preview.png'));
}

console.log(
  `Copied web/assets -> dist/assets, ${copiedJson} JSON files -> dist/data, and ${copiedPkg} WASM pkg files -> dist/pkg`,
);
