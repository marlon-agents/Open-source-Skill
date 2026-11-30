import { defineConfig, type Plugin } from 'vite';
import { existsSync, readFileSync } from 'node:fs';
import { extname, resolve } from 'node:path';

const ROOT_DIR = import.meta.dirname;
const DATA_DIR = resolve(ROOT_DIR, 'data');
const PKG_DIR = resolve(ROOT_DIR, 'web/pkg');

const MIME_BY_EXT: Record<string, string> = {
  '.json': 'application/json; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.mjs': 'text/javascript; charset=utf-8',
  '.wasm': 'application/wasm',
  '.d.ts': 'text/plain; charset=utf-8',
};

/**
 * Serves root `data/*.json` and `web/pkg/*` during `vite dev` so the multi-page
 * Rust/WASM landing page and storefront resolve local assets cleanly.
 */
function serveLocalDataAndPkgPlugin(): Plugin {
  return {
    name: 'openskill-local-data-and-pkg',
    configureServer(server) {
      server.middlewares.use((req, res, next) => {
        if (!req.url || (req.method !== 'GET' && req.method !== 'HEAD')) {
          return next();
        }
        const pathname = req.url.split('?')[0];

        const dataMatch = pathname.match(/^\/data\/([a-z0-9_-]+\.json)$/i);
        if (dataMatch) {
          const filePath = resolve(DATA_DIR, dataMatch[1]);
          if (existsSync(filePath)) {
            res.statusCode = 200;
            res.setHeader('Content-Type', 'application/json; charset=utf-8');
            res.setHeader('Cache-Control', 'no-store');
            res.end(req.method === 'HEAD' ? undefined : readFileSync(filePath));
            return;
          }
        }

        const pkgMatch = pathname.match(/^\/pkg\/([a-z0-9_.-]+)$/i);
        if (pkgMatch) {
          const filePath = resolve(PKG_DIR, pkgMatch[1]);
          if (existsSync(filePath)) {
            const mime = MIME_BY_EXT[extname(filePath).toLowerCase()] || 'application/octet-stream';
            res.statusCode = 200;
            res.setHeader('Content-Type', mime);
            res.setHeader('Cache-Control', 'no-store');
            res.end(req.method === 'HEAD' ? undefined : readFileSync(filePath));
            return;
          }
        }

        return next();
      });
    },
  };
}

export default defineConfig({
  root: resolve(ROOT_DIR, 'web'),
  base: './',
  plugins: [serveLocalDataAndPkgPlugin()],
  resolve: {
    alias: {
      '@': resolve(ROOT_DIR, './web/src'),
    },
  },
  server: {
    port: 1421,
    strictPort: true,
  },
  preview: {
    port: 4173,
    strictPort: false,
  },
  build: {
    outDir: resolve(ROOT_DIR, 'dist'),
    emptyOutDir: true,
    rollupOptions: {
      input: {
        landing: resolve(ROOT_DIR, 'web/index.html'),
        store: resolve(ROOT_DIR, 'web/store.html'),
      },
    },
  },
});
