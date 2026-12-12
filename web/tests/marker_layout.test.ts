import assert from 'node:assert/strict';
import { clipSpan, markerLayout } from '../src/features/playback/markerLayout';

// Keep every dense S5 input accessible, including relative-clock ties.
const times = [9.15e6, 9.95e6, 11.95e6, 13.15e6, 13.95e6, 14.75e6, 15.55e6, 16.35e6];
for (const width of [180, 600, 1200]) {
  const layout = markerLayout(times, 120e6, width);
  assert.ok(layout.count <= 2);
  assert.deepEqual(
    layout.groups.flatMap((g) => g.indices).sort((a, b) => a - b),
    times.map((_, i) => i),
  );
  for (const a of layout.groups)
    for (const b of layout.groups) {
      if (a.row === b.row && a.first < b.first)
        assert.ok(((times[b.first] - times[a.first]) / 120e6) * width >= 27);
    }
}
assert.deepEqual(
  markerLayout([0, 0, 0, 0], 0, 100).groups.map((g) => g.indices),
  [[0], [1, 2, 3]],
);
assert.equal(markerLayout([], 100, 0).count, 1);
assert.equal(markerLayout([0, 50, 100], 100, 100).groups.length, 3);
assert.deepEqual(clipSpan(10, 30, 20, 40), { left: '0%', width: '50%' });
assert.deepEqual(clipSpan(25, 60, 20, 40), { left: '25%', width: '75%' });
assert.equal(clipSpan(0, 10, 20, 40), null);

const expanded = markerLayout([0, 0, 0, 1, 100], 100, 100, false);
assert.equal(expanded.count, 4);
assert.deepEqual(
  expanded.groups.map((g) => g.indices),
  [[0], [1], [2], [3], [4]],
);
