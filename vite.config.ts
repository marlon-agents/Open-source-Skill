import { defineConfig, type Plugin } from 'vite';
import { existsSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';

const ROOT_DIR = import.meta.dirname;
const DATA_DIR = resolve(ROOT_DIR, 'data');

/**
 * Serves JSON snapshots from root data/ during `vite dev` so `./data/*.json`
 * resolves locally without requiring raw.githubusercontent fetches.
 */
function serveLocalDataPlugin(): Plugin {
  return {
    name: 'openskill-local-data',
    configureServer(server) {
      server.middlewares.use((req, res, next) => {
        if (!req.url || (req.method !== 'GET' && req.method !== 'HEAD')) {
          return next();
        }
        const pathname = req.url.split('?')[0];
        const match = pathname.match(/^\/data\/([a-z0-9_-]+\.json)$/i);
        if (!match) {
          return next();
        }
        const filePath = resolve(DATA_DIR, match[1]);
        if (!existsSync(filePath)) {
          return next();
        }
        res.statusCode = 200;
        res.setHeader('Content-Type', 'application/json; charset=utf-8');
        res.setHeader('Cache-Control', 'no-store');
        res.end(req.method === 'HEAD' ? undefined : readFileSync(filePath));
      });
    },
  };
}

export default defineConfig({
  root: resolve(ROOT_DIR, 'web'),
  base: './',
  plugins: [serveLocalDataPlugin()],
  resolve: {
    alias: {
      '@': resolve(ROOT_DIR, './web/src'),
    },
  },
  server: {
    port: 1421,
    strictPort: false,
  },
  preview: {
    port: 4173,
    strictPort: false,
  },
  build: {
    outDir: resolve(ROOT_DIR, 'dist'),
    emptyOutDir: true,
  },
});
