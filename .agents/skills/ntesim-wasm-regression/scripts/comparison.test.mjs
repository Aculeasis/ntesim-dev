import assert from "node:assert/strict";
import test from "node:test";
import { compareTeam, summarize, NOISE_PERCENT } from "./comparison.mjs";

async function simulate(times) {
  const calls = [];
  const result = await compareTeam(async (side) => {
    calls.push(side);
    return { side, ms: times.shift(), trials: 1000, samples: side };
  });
  assert.equal(times.length, 0);
  assert.equal(
    calls.join(""),
    "ABABABAB" + (result.recheck.length ? "BA".repeat(5) : ""),
  );
  return result;
}

const warmup = [4000, 1000];
const three = (a, b) => [a, b, a, b, a, b];
const five = (b, a) => Array(5).fill([b, a]).flat();

test("strict threshold in both directions, including reverse pairs", async () => {
  for (const sign of [-1, 1]) {
    const edge = 100 + sign * NOISE_PERCENT;
    const primary = 100 + sign * 20;
    const initial = await simulate([...warmup, ...three(100, edge)]);
    assert.equal(initial.repeat, null);
    for (const [b, confirmed] of [
      [edge, false],
      [100 - sign * 20, false],
      [primary, true],
    ]) {
      const row = await simulate([
        ...warmup,
        ...three(100, primary),
        ...five(b, 100),
      ]);
      assert.equal(row.delta, sign * 20);
      assert.equal(row.repeat, b - 100);
      assert.equal(row.confirmed, confirmed);
    }
  }
});

test("primary totals include all complete teams once, independent of warmup and recheck cost", async () => {
  const slower = await simulate([
    ...warmup,
    100,
    120,
    100,
    120,
    100,
    60,
    ...five(1300, 1000),
  ]);
  const faster = await simulate([
    ...warmup,
    ...three(200, 160),
    ...five(400, 400),
  ]);
  const summary = summarize([faster, slower]);
  assert.equal(summary.median, 0);
  assert.equal(summary.total, (-100 * 120) / 900);
  assert.equal(summary.rechecked, 2);
  assert.deepEqual(summary.confirmed, [slower]);
  assert.equal(slower.changed, true);
});

test("inconsistent recheck samples cannot produce a comparison", async () => {
  let count = 0;
  await assert.rejects(
    compareTeam(async (side) => ({
      side,
      ms: side === "A" ? 100 : 130,
      trials: 1000,
      samples: ++count > 8 ? "changed" : "stable",
    })),
    /Inconsistent/,
  );
});
