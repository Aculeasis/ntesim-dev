import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const root = fileURLToPath(new URL('../src/', import.meta.url));
const ts = createRequire(import.meta.url)('typescript');
const forbidden = {
  domain: ['app', 'components', 'features', 'infrastructure', 'react', 'react-dom'],
  infrastructure: ['app', 'components', 'features', 'react', 'react-dom'],
  components: ['app', 'features', 'infrastructure'],
  features: ['app'],
};

function checkImports(file, source, edges) {
  const [layer, feature] = file.split('/');
  for (const { fileName } of ts.preProcessFile(source, true, true).importedFiles) {
    const target = fileName.startsWith('.')
      ? path.posix.join(path.posix.dirname(file), fileName)
      : fileName.replace(/^\/src\//, '');
    const [dependency, other] = target.split('/');
    assert.ok(!forbidden[layer]?.includes(dependency), `${file} cannot import ${fileName}`);
    if (layer === 'features' && dependency === layer && feature !== other) {
      if (!edges.has(feature)) edges.set(feature, new Set());
      edges.get(feature).add(other);
    }
  }
}

function checkFeaturePaths(edges, feature, route = []) {
  assert.ok(!route.includes(feature), [...route, feature].join(' -> '));
  for (const next of edges.get(feature) ?? []) checkFeaturePaths(edges, next, [...route, feature]);
}

for (const source of [
  "export type { Card as Other } from '../../features/team/Card';",
  "import '../../components/ui/Panel';",
  "const lazy = import('../nested/../../infrastructure/worker');",
  "import type { Component as View } from 'react';",
]) {
  assert.throws(() => checkImports('domain/nested/helper.ts', source, new Map()), /cannot import/);
}
const edges = new Map();
function walk(dir) {
  return readdirSync(dir, { withFileTypes: true }).flatMap((e) =>
    e.isDirectory() ? walk(path.join(dir, e.name)) : [path.join(dir, e.name)],
  );
}
const files = walk(root),
  code = files.filter((f) => /\.(ts|tsx|css)$/.test(f));
for (const file of walk(fileURLToPath(new URL('../tests/', import.meta.url)))) {
  if (!/\.(mjs|ts|tsx)$/.test(file)) continue;
  assert.ok(
    readFileSync(file, 'utf8').split('\n').length <= 350,
    `${file}: split test modules exceeding 350 lines`,
  );
}
for (const file of code) {
  const source = readFileSync(file, 'utf8');
  assert.ok(source.split('\n').length <= 350, `${file}: split modules exceeding 350 lines`);
  assert.doesNotMatch(source, /@ts-ignore|@ts-nocheck|\bas any\b|dangerouslySetInnerHTML/);
  assert.doesNotMatch(file, /kqm/i);
  if (!file.endsWith('.css'))
    checkImports(path.relative(root, file).split(path.sep).join('/'), source, edges);
}
for (const feature of edges.keys()) checkFeaturePaths(edges, feature);
assert.ok(!files.some((f) => f.endsWith('.js')), 'Application source is TypeScript');
assert.ok(
  !files.some((file) => file.includes(path.join('domain', 'language'))),
  'Rust owns the source compiler',
);
for (const file of code)
  assert.doesNotMatch(
    readFileSync(file, 'utf8'),
    /class ExactNumber|class Parser\b|function compileNte\b/,
    'No shadow compiler or exact arithmetic in Studio',
  );
console.log(
  `Architecture: ${code.length} modules/styles under 350 lines, inward dependencies and no untyped escape hatches or legacy application JS`,
);
