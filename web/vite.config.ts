import { fileURLToPath } from 'node:url';
import path from 'node:path';
import { readdirSync, writeFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { defineConfig, type Plugin } from '../cache/web/node_modules/vite/dist/node/index.js';
import react from '../cache/web/node_modules/@vitejs/plugin-react/dist/index.js';
import { presetDirectory, syncStudioPresets, checkTeamCatalog } from '../tools/studio_presets.mjs';
import { buildReference } from './reference.ts';
const python = process.platform === 'win32' ? 'python' : 'python3';
const root = fileURLToPath(new URL('../', import.meta.url)),
  modules = path.join(root, 'cache/web/node_modules'),
  out = path.join(root, 'target/web');
const studioBuild = JSON.parse(
  execFileSync(python, [path.join(root, 'tools/studio_build.py')], {
    cwd: root,
    encoding: 'utf8',
  }),
);
function codecDevSources(): Plugin {
  const directory = path.join(modules, '@bokuweb/zstd-wasm/dist/web');
  return {
    name: 'ntesim-codec-dev-sources',
    apply: 'serve',
    enforce: 'pre',
    load(id) {
      const file = id.split('?')[0],
        relative = path.relative(directory, file);
      if (relative.startsWith('..') || path.isAbsolute(relative) || !file.endsWith('.js')) return;
      // The pinned npm package includes maps to lib/*.ts, but omits those sources.
      // Remove only its broken map references before Vite tries to load them.
      return {
        code: readFileSync(file, 'utf8').replace(/^\/\/# sourceMappingURL=.*$/gm, ''),
        map: null,
      };
    },
  };
}
function enginePreload(): Plugin {
  const file = path.join(root, 'target/wasm-bindgen/ntesim_wasm_bg.wasm').replaceAll('\\', '/');
  return {
    name: 'ntesim-engine-preload',
    transformIndexHtml: {
      order: 'pre',
      handler(_html, context) {
        return [
          {
            tag: 'link',
            attrs: {
              rel: 'preload',
              // Dev imports use Vite's filesystem URL; build rewrites the relative asset.
              href: context.server
                ? '/@fs/' + file.replace(/^\//, '')
                : path.relative(path.join(root, 'web'), file).replaceAll('\\', '/'),
              as: 'fetch',
              type: 'application/wasm',
              crossorigin: '',
            },
            injectTo: 'head-prepend',
          },
        ];
      },
    },
  };
}

function languageReference(): Plugin {
  const catalog = path.join(presetDirectory, 'index.json');
  let dev = false;
  return {
    name: 'ntesim-language-reference',
    configResolved(config) {
      dev = config.command === 'serve';
    },
    // Keep the hashed module URL available before the first import, even if it fails.
    load(id) {
      if (!id.endsWith('.ts?locale-url')) return;
      const entry = id.slice(0, -'?locale-url'.length);
      if (dev) {
        const url = '/' + path.relative(path.join(root, 'web'), entry).replaceAll('\\', '/');
        return 'export default ' + JSON.stringify(url);
      }
      const ref = this.emitFile({ type: 'chunk', id: entry, preserveSignature: 'strict' });
      return 'export default import.meta.ROLLUP_FILE_URL_' + ref;
    },
    transform(markdown, id) {
      if (!/\/docs\/(?:[\w-]+\.)?NTE_DSL\.md$/.test(id)) return;
      this.addWatchFile(catalog);
      const { scripts } = JSON.parse(readFileSync(catalog, 'utf8'));
      try {
        return {
          code: 'export default ' + JSON.stringify(buildReference(markdown, scripts)),
          map: null,
        };
      } catch (error) {
        if (id.endsWith('/docs/NTE_DSL.md')) throw error;
        // A removed preset can leave an older translation with a stale example link.
        this.warn(String(error));
        return 'export default undefined';
      }
    },
  };
}

function studioPresets(): Plugin {
  return {
    name: 'ntesim-studio-presets',
    buildStart() {
      syncStudioPresets();
      checkTeamCatalog();
      this.addWatchFile(presetDirectory);
    },
    configureServer(server) {
      server.watcher.add(presetDirectory);
      const sync = (file: string) => {
        const relative = path.relative(presetDirectory, file);
        if (relative.startsWith('..') || path.isAbsolute(relative)) return;
        try {
          syncStudioPresets();
          checkTeamCatalog();
        } catch (error) {
          server.ws.send({ type: 'error', err: { message: String(error), stack: '' } });
        }
      };
      server.watcher.on('add', sync).on('change', sync).on('unlink', sync);
    },
  };
}
function retireOfflineWorker(): Plugin {
  return {
    name: 'ntesim-dev-worker',
    apply: 'serve',
    configureServer(server) {
      // Answer update checks from an old release before Vite falls back to index.html.
      server.middlewares.use((request, response, next) => {
        if (request.url !== '/sw.js') return next();
        response.writeHead(200, {
          'Content-Type': 'text/javascript',
          'Cache-Control': 'no-store',
        });
        response.end(readFileSync(path.join(root, 'web/dev-worker.js')));
      });
    },
  };
}
function offline(): Plugin {
  return {
    name: 'ntesim-offline',
    apply: 'build',
    closeBundle() {
      execFileSync(python, [path.join(root, 'tools/browser_distribution.py'), 'stage', out], {
        cwd: root,
        stdio: 'inherit',
        env: {
          ...process.env,
          NTESIM_BUILD_STARTED_AT: studioBuild.build_started_at,
          NTESIM_STUDIO_BUILD: JSON.stringify(studioBuild),
        },
      });
      const files = (dir: string): string[] =>
        readdirSync(dir, { withFileTypes: true }).flatMap((entry) =>
          entry.isDirectory()
            ? files(path.join(dir, entry.name))
            : [path.relative(out, path.join(dir, entry.name)).replaceAll('\\', '/')],
        );
      const assets = files(out)
        .filter((file) => file !== 'sw.js')
        .sort();
      const hash = createHash('sha256');
      for (const file of assets) {
        hash.update(file);
        hash.update(readFileSync(path.join(out, file)));
      }
      const version = hash.digest('hex').slice(0, 16);
      const source = readFileSync(path.join(root, 'web/offline-worker.template.js'), 'utf8')
        .replace('__CACHE_VERSION__', version)
        .replace(
          '__OPTIONAL_ASSETS__',
          JSON.stringify(
            assets.filter((file) => file.startsWith('assets/locale-')).map((file) => './' + file),
          ),
        )
        .replace(
          '__ASSET_MANIFEST__',
          JSON.stringify([
            './',
            ...assets
              .filter((file) => !file.startsWith('assets/locale-'))
              .map((file) => './' + file),
          ]),
        );
      writeFileSync(path.join(out, 'sw.js'), source);
    },
  };
}
export default defineConfig({
  define: { __STUDIO_BUILD__: JSON.stringify(studioBuild) },
  base: './',
  cacheDir: path.join(root, 'cache/vite'),
  publicDir: 'public',
  plugins: [
    codecDevSources(),
    enginePreload(),
    studioPresets(),
    languageReference(),
    react({
      exclude: [/[\\/]node_modules[\\/]/, /[\\/]\.?cache[\\/]/],
      babel: { compact: true },
    }),
    retireOfflineWorker(),
    offline(),
  ],
  resolve: {
    alias: [
      {
        find: /^@report-codec-wasm(?=\?|$)/,
        replacement: path.join(modules, '@bokuweb/zstd-wasm/dist/web/zstd.wasm'),
      },
      {
        find: '@bokuweb/zstd-wasm',
        replacement: path.join(modules, '@bokuweb/zstd-wasm/dist/web/index.web.js'),
      },
      { find: 'html-to-image', replacement: path.join(modules, 'html-to-image/es/index.js') },
      { find: /^react-dom(\/.*)?$/, replacement: path.join(modules, 'react-dom') + '$1' },
      { find: /^react(\/.*)?$/, replacement: path.join(modules, 'react') + '$1' },
    ],
    dedupe: ['react', 'react-dom'],
  },
  optimizeDeps: { exclude: ['@bokuweb/zstd-wasm'] },
  build: { outDir: out, emptyOutDir: true },
  worker: { format: 'es' },
  server: {
    host: '127.0.0.1',
    port: 5173,
    strictPort: true,
    headers: { 'Cache-Control': 'no-store' },
    fs: { allow: [root] },
  },
});
