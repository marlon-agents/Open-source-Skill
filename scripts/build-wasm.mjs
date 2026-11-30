// Compiles `crates/openskill-web` to wasm32-unknown-unknown and runs `wasm-bindgen` into `web/pkg/`.
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const outDir = resolve(root, 'web/pkg');
const wasmPath = resolve(root, 'target/wasm32-unknown-unknown/release/openskill_web.wasm');

const localBinWin = resolve(root, '.tools/wasm-bindgen/wasm-bindgen.exe');
const localBinUnix = resolve(root, '.tools/wasm-bindgen/wasm-bindgen');

function resolveWasmBindgen() {
  if (process.platform === 'win32' && existsSync(localBinWin)) return localBinWin;
  if (existsSync(localBinUnix)) return localBinUnix;
  return 'wasm-bindgen';
}

console.log('[wasm:build] Building openskill-web (wasm32-unknown-unknown --release)...');
execFileSync(
  'cargo',
  ['build', '-p', 'openskill-web', '--target', 'wasm32-unknown-unknown', '--release'],
  { cwd: root, stdio: 'inherit' },
);

if (!existsSync(wasmPath)) {
  throw new Error(`Expected WASM artifact not found at ${wasmPath}`);
}

mkdirSync(outDir, { recursive: true });
const bindgenCmd = resolveWasmBindgen();
console.log(`[wasm:build] Running ${bindgenCmd} -> web/pkg/`);
execFileSync(
  bindgenCmd,
  ['--target', 'web', '--no-typescript', '--out-dir', outDir, wasmPath],
  { cwd: root, stdio: 'inherit' },
);

console.log('[wasm:build] Done -> web/pkg/openskill_web.js + openskill_web_bg.wasm');
