// Copies static assets (icons) and catalog JSON files into dist/ for static preview & GitHub Pages.
import { cpSync, existsSync, mkdirSync, readdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const distDir = resolve(root, 'dist');

// 1. Copy web/assets -> dist/assets (if present)
const assetsSrc = resolve(root, 'web/assets');
if (existsSync(assetsSrc)) {
  const assetsDest = resolve(distDir, 'assets');
  mkdirSync(assetsDest, { recursive: true });
  cpSync(assetsSrc, assetsDest, { recursive: true });
}

// 2. Copy data/*.json -> dist/data/ so ./data/catalog-seed.json and ./data/categories.json work locally & on Pages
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

console.log(`Copied static assets -> dist/assets and ${copiedJson} JSON files -> dist/data`);
