import assert from 'node:assert/strict';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { Metrics, Sources } from '../src/features/compare/Panels.tsx';
import { Distribution } from '../src/features/compare/Distribution.tsx';
import * as codec from '../../cache/web/node_modules/@bokuweb/zstd-wasm/dist/common/index.node.js';
import {
  snapshot,
  mismatch,
  validateSnapshot,
  contributions,
} from '../src/domain/reports/comparison.ts';
import { scriptChanges } from '../src/features/compare/changes.ts';
import {
  encodeComparisonRecord,
  decodeComparisonRecord,
} from '../src/infrastructure/storage/comparison-record.ts';
import {
  ComparisonHistory,
  emptyIndex,
  updateIndex,
} from '../src/infrastructure/storage/comparison-history.ts';
import {
  encodeContainer,
  decodeContainer,
} from '../src/infrastructure/storage/report-container.ts';

function checkZeroBoundary() {
  const series = (dps) => ({ samples: { dps }, means: { dps: 20 } });
  const a = series([20, 20, 20, 20]);
  const plot = (b) => renderToStaticMarkup(createElement(Distribution, { a, b }));
  const mixed = plot(series([5, 19.5, 20.5, 35]));
  assert.match(mixed, /DPS difference · B − A/);
  assert.match(mixed, /Seed pairs/);
  assert.match(mixed, /B higher in <b>50%<\/b> of pairs/);
  const bars = [...mixed.matchAll(/<rect x="([^"]+)"[^>]* width="([^"]+)"/g)];
  assert.equal(bars.length, 4);
  const zero = Number(mixed.match(/class="ref" x1="([^"]+)"/)[1]);
  const leftEdge = Number(bars[1][1]) + Number(bars[1][2]);
  const rightEdge = Number(bars[2][1]);
  assert.ok(leftEdge < zero && zero < rightEdge);
  assert.ok(rightEdge - leftEdge < Number(bars[1][2]), 'No empty bin at zero');
  assert.ok(Math.abs((leftEdge + rightEdge) / 2 - zero) < 1e-6);
  assert.match(plot(a), /Tied · 4 pairs/);
}

export async function checkComparison(engine, result, partial) {
  checkZeroBoundary();
  const context = engine.invoke('studio_comparison_context', result.compiled).data;
  const make = (r) => snapshot(r, context, 'Example', 'key', 123);
  assert.throws(() => make(partial), /complete/);
  assert.throws(
    () => make({ ...result, report: { ...result.report, game_dps_computed: false } }),
    /complete/,
  );
  assert.throws(() => make({ ...result, samples: result.samples.toReversed() }), /seed/);
  const item = make(result),
    { summary } = item;
  const compared = {
    a: { ...item, means: { ...item.means, dps: 44066.6272 } },
    b: { ...item, means: { ...item.means, dps: 44710.41985 } },
  };
  const metrics = renderToStaticMarkup(createElement(Metrics, compared));
  for (const value of ['44,066.63', '44,710.42', '+643.79', '+1.46%'])
    assert.ok(metrics.includes(value));
  const sources = renderToStaticMarkup(createElement(Sources, compared));
  assert.match(sources, /aria-pressed="true"[^>]*>By ability/);
  assert.match(sources, /A<\/span> DPS.*B<\/span> DPS.*Δ DPS.*Δ %/);
  assert.equal(item.source, result.compiled.input.source);
  assert.equal(item.samples.dps.length, result.trials);
  assert.equal('report' in item, false);
  await codec.init();
  const load = async () => codec;
  const json = (value) => new TextEncoder().encode(JSON.stringify(value));
  const stored = encodeComparisonRecord(item, result.samples);
  const fixed = JSON.parse(new TextDecoder().decode(stored));
  assert.equal(fixed.samples.relativeUs, result.samples[0].relative_elapsed_us);
  assert.ok(!('dps' in fixed.samples));
  const body = await encodeContainer(stored, load);
  const decoded = decodeComparisonRecord(await decodeContainer(body, load), summary);
  assert.deepEqual(decoded, item);
  assert.deepEqual(decodeComparisonRecord(json(item), summary), item);

  // Vary the actual clock independently of the configured duration.
  const varied = structuredClone(result.samples);
  const rates = structuredClone(item);
  varied[0].relative_elapsed_us = 1234567;
  rates.samples.dps[0] = rates.samples.damage[0] / (1234567 / 1e6);
  const variable = encodeComparisonRecord(rates, varied);
  assert.deepEqual(
    JSON.parse(new TextDecoder().decode(variable)).samples.relativeUs,
    varied.map((sample) => sample.relative_elapsed_us),
  );
  assert.deepEqual(decodeComparisonRecord(variable, summary), rates);
  // Preserve explicit observations if the clock does not reproduce the exact rate.
  assert.deepEqual(decodeComparisonRecord(encodeComparisonRecord(item, varied), summary), item);
  for (const relativeUs of [0, -1, 0.5, '100', null, [], [1234567], Array(summary.count).fill(0)]) {
    const invalid = { ...fixed, samples: { ...fixed.samples, relativeUs } };
    assert.throws(
      () => decodeComparisonRecord(json(invalid), summary),
      /Invalid comparison samples/,
    );
  }
  assert.throws(() =>
    decodeComparisonRecord(json({ ...item, samples: { ...item.samples, relativeUs: 1 } }), summary),
  );
  assert.throws(() =>
    validateSnapshot({ ...item, samples: { ...item.samples, dps: [] } }, summary),
  );
  assert.equal(mismatch(summary, decoded.summary), null);
  assert.match(
    mismatch(
      { ...summary, first: '9007199254740993', count: 3 },
      { ...summary, first: '42', count: 2 },
    ),
    /A 9007199254740993–9007199254740995, B 42–43/,
  );
  for (const key of [
    'first',
    'count',
    'limit',
    'engine',
    'context',
    'targets',
    'victory',
    'team',
  ]) {
    assert.ok(mismatch(summary, { ...summary, [key]: null }));
  }
  const changes = contributions(item, { ...item, sources: [] }, true);
  assert.ok(changes.length && changes.every((row) => row.b === 0));
  const add = { type: 'add', summary, body };
  const fallback = new ComparisonHistory();
  assert.equal((await fallback.update(add)).baseline, 1);
  assert.ok(fallback.temporary);
  assert.ok(fallback.canClear);
  await assert.rejects(
    fallback.update({ ...add, body: { byteLength: 33 * 1024 * 1024 } }),
    /exceeds/,
  );
  assert.equal((await fallback.update()).rows.length, 1);
  await fallback.update({ type: 'clear' });
  assert.equal(fallback.canClear, false);
  assert.deepEqual(
    scriptChanges('same\na\nx\nb', 'same\nc\nx\nd').map((line) => line.value),
    ['a', 'c', 'b', 'd'],
  );
  assert.deepEqual(scriptChanges('a\r\nb', 'a\nb'), []);
  const diff = scriptChanges('mint add stats atk=420 cr%=0.5;', 'mint add stats atk=520 cr%=0.5;');
  assert.deepEqual(
    diff.map((line) => line.value.slice(...line.range)),
    ['atk=420', 'atk=520'],
  );
  assert.ok(scriptChanges('a\nx\nb', 'a\nb').every((line) => !line.range));
  let index = updateIndex(emptyIndex(), add);
  assert.equal(index.baseline, 1);
  index = updateIndex(index, add);
  index = updateIndex(index, { type: 'choose', baseline: 1, manual: 2 });
  for (let i = 0; i < 4; i++)
    index = updateIndex(index, { ...add, body: { byteLength: 15 * 1024 * 1024 } });
  assert.deepEqual(
    index.rows.map((row) => row.id),
    [6, 5, 2, 1],
  );
  for (let i = 0; i < 1001; i++)
    index = updateIndex(index, { ...add, summary: { ...summary, key: 'run' + i } });
  assert.equal(index.rows.length, 1000);
  assert.deepEqual(
    index.rows.slice(-2).map((row) => row.id),
    [2, 1],
  );
  assert.equal(updateIndex(index, { type: 'clear' }).rows.length, 0);
}
