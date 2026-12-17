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

export async function compareTeam(measure) {
  const warmup = [await measure("A"), await measure("B")];
  const [refA, refB] = warmup;
  if (refA.trials !== refB.trials) throw new Error("Different trial counts");

  async function pairs(order, count, runs) {
    const changes = [];
    for (let i = 0; i < count; i++) {
      const first = await measure(order[0]);
      const second = await measure(order[1]);
      runs.push(first, second);
      // The reference is always A, including when B ran first.
      const [a, b] = order === "AB" ? [first, second] : [second, first];
      if (
        a.trials !== refA.trials ||
        b.trials !== refB.trials ||
        a.samples !== refA.samples ||
        b.samples !== refB.samples
      )
        throw new Error("Inconsistent trials within a build");
      changes.push(change(a.ms, b.ms));
    }
    return median(changes);
  }

  const runs = [],
    recheck = [];
  const delta = await pairs("AB", 3, runs);
  const repeat =
    Math.abs(delta) > NOISE_PERCENT ? await pairs("BA", 5, recheck) : null;
  const confirmed =
    repeat !== null && Math.sign(delta) * repeat > NOISE_PERCENT;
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
  // Give every scenario exactly three timed runs per side, even after a recheck.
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
