// Nearest-rank p95 of absolute paired medians on identical WASM, rounded up.
export const NOISE_PERCENT = 6;

function median(values) {
  const sorted = values.toSorted((a, b) => a - b);
  const mid = Math.floor(sorted.length / 2);
  return sorted.length % 2 ? sorted[mid] : (sorted[mid - 1] + sorted[mid]) / 2;
}

function change(a, b) {
  return (100 * (b - a)) / a;
}

export function comparisonProtocol(warmupPairs = 1, balancedPairs = null) {
  if (!Number.isInteger(warmupPairs) || warmupPairs < 1)
    throw new Error("Warmup pairs must be a positive integer");
  if (
    balancedPairs !== null &&
    (!Number.isInteger(balancedPairs) || balancedPairs < 4 || balancedPairs % 4)
  )
    throw new Error("Balanced pairs must be a positive multiple of four");
  const balanced = (count, reverse) =>
    Array.from({ length: count }, (_, i) =>
      (i % 4 === 0 || i % 4 === 3) !== reverse ? "AB" : "BA",
    );
  return {
    warmup: Array.from({ length: warmupPairs }, (_, i) =>
      i % 2 ? "BA" : "AB",
    ),
    primary:
      balancedPairs === null
        ? ["AB", "AB", "AB"]
        : balanced(balancedPairs, false),
    confirmation:
      balancedPairs === null
        ? Array(5).fill("BA")
        : balanced(balancedPairs + 4, true),
  };
}

export async function compareTeam(
  measure,
  noisePercent = NOISE_PERCENT,
  { warmupPairs = 1, balancedPairs = null } = {},
) {
  if (!Number.isFinite(noisePercent) || noisePercent < 0)
    throw new Error("Noise threshold must be a finite nonnegative percentage");
  const protocol = comparisonProtocol(warmupPairs, balancedPairs);
  const warmup = [];
  for (const order of protocol.warmup)
    for (const side of order) warmup.push(await measure(side));
  const [refA, refB] = warmup;
  if (refA.trials !== refB.trials) throw new Error("Different trial counts");

  function validate(run) {
    const ref = run.side === "A" ? refA : refB;
    if (run.trials !== ref.trials || run.samples !== ref.samples)
      throw new Error("Inconsistent trials within a build");
  }
  for (const run of warmup) validate(run);

  async function pairs(orders, runs) {
    const changes = [];
    for (const order of orders) {
      const first = await measure(order[0]);
      const second = await measure(order[1]);
      runs.push(first, second);
      // The reference is always A, including when B ran first.
      const [a, b] = order === "AB" ? [first, second] : [second, first];
      validate(a);
      validate(b);
      changes.push(change(a.ms, b.ms));
    }
    return median(changes);
  }

  const runs = [],
    recheck = [];
  const delta = await pairs(protocol.primary, runs);
  const repeat =
    Math.abs(delta) > noisePercent
      ? await pairs(protocol.confirmation, recheck)
      : null;
  const confirmed = repeat !== null && Math.sign(delta) * repeat > noisePercent;
  return {
    warmup,
    runs,
    recheck,
    delta,
    repeat,
    confirmed,
    changed: refA.samples !== refB.samples,
  };
}

export function summarize(teams) {
  // Include primary runs only, with equal repetition counts for every scenario.
  const totals = { A: 0, B: 0 };
  for (const team of teams) {
    for (const run of team.runs) totals[run.side] += run.ms;
  }
  return {
    median: median(teams.map((team) => team.delta)),
    total: change(totals.A, totals.B),
    rechecked: teams.filter((team) => team.repeat !== null).length,
    confirmed: teams
      .filter((team) => team.confirmed)
      .sort((a, b) => Math.abs(b.delta) - Math.abs(a.delta)),
  };
}
