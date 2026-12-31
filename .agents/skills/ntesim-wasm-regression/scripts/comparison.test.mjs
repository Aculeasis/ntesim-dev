import assert from "node:assert/strict";
import test from "node:test";
import {
  compareTeam,
  comparisonProtocol,
  summarize,
  NOISE_PERCENT,
} from "./comparison.mjs";

async function simulate(times, noisePercent) {
  const calls = [];
  const result = await compareTeam(async (side) => {
    calls.push(side);
    return { side, ms: times.shift(), trials: 1000, samples: side };
  }, noisePercent);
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

test("machine-specific threshold controls primary and reverse confirmation", async () => {
  const skipped = await simulate([...warmup, ...three(100, 110)], 12);
  assert.equal(skipped.repeat, null);
  const confirmed = await simulate(
    [...warmup, ...three(100, 104), ...five(104, 100)],
    3,
  );
  assert.equal(confirmed.confirmed, true);
  const boundary = await simulate([...warmup, ...three(100, 103)], 3);
  assert.equal(boundary.repeat, null);
});

test("invalid thresholds fail before requesting any measurements", async () => {
  for (const value of [-1, NaN, Infinity]) {
    await assert.rejects(
      compareTeam(() => assert.fail("must not measure"), value),
      /Noise threshold/,
    );
  }
});

test("balanced blocks have equal order counts and equal average positions", () => {
  for (const count of [4, 8, 12]) {
    const protocol = comparisonProtocol(3, count);
    assert.deepEqual(protocol.warmup, ["AB", "BA", "AB"]);
    for (const orders of [protocol.primary, protocol.confirmation]) {
      const positions = (order) =>
        orders.flatMap((value, index) => (value === order ? [index] : []));
      const ab = positions("AB"),
        ba = positions("BA");
      assert.equal(ab.length, ba.length);
      assert.equal(
        ab.reduce((a, b) => a + b, 0),
        ba.reduce((a, b) => a + b, 0),
      );
    }
    assert.equal(protocol.confirmation[0], "BA");
  }
});

test("balanced confirmation stays independent and uses A as denominator", async () => {
  const calls = [];
  const result = await compareTeam(
    async (side) => {
      calls.push(side);
      return {
        side,
        ms: side === "A" ? 100 : 110,
        trials: 1000,
        samples: side,
      };
    },
    3,
    { warmupPairs: 3, balancedPairs: 4 },
  );
  const protocol = comparisonProtocol(3, 4);
  assert.equal(
    calls.join(""),
    [...protocol.warmup, ...protocol.primary, ...protocol.confirmation].join(
      "",
    ),
  );
  assert.equal(result.warmup.length, 6);
  assert.equal(result.runs.length, 8);
  assert.equal(result.recheck.length, 16);
  assert.equal(result.delta, 10);
  assert.equal(result.repeat, 10);
  assert.equal(result.confirmed, true);
  assert.equal(summarize([result]).total, 10);
});

test("balanced order cancels an alternating first/second request penalty", async () => {
  let call = 0;
  const result = await compareTeam(
    async (side) => ({
      side,
      ms: ++call % 2 ? 102 : 98,
      trials: 10,
      samples: side,
    }),
    1,
    { warmupPairs: 2, balancedPairs: 4 },
  );
  assert.ok(Math.abs(result.delta) < 0.1);
  assert.equal(result.repeat, null);
});

test("extra warmups must preserve each build's trial identity", async () => {
  let call = 0;
  await assert.rejects(
    compareTeam(
      async (side) => ({
        side,
        ms: 100,
        trials: 1,
        samples: ++call > 2 ? "changed" : side,
      }),
      3,
      { warmupPairs: 2 },
    ),
    /Inconsistent/,
  );
  for (const options of [
    { warmupPairs: 0 },
    { balancedPairs: 2 },
    { balancedPairs: 6 },
  ])
    await assert.rejects(
      compareTeam(() => assert.fail("must not measure"), 3, options),
      /pairs/,
    );
});
