import { duration, tr } from '../locale';
import type { TrialResult } from '../contracts/trials';
import { sameObservation } from './identity';

export type Summary = {
  key: string;
  name: string;
  time: number;
  first: string;
  count: number;
  context: string;
  engine: string;
  team: string[];
  targets: number;
  limit: number;
  victory: boolean;
  dps: number;
};

export type Measurement = 'dps' | 'damage' | 'hits' | 'duration';
export type CharacterMetric = 'dps' | 'hits' | 'field';
export type Snapshot = {
  summary: Summary;
  source: string;
  means: Record<Measurement, number>;
  samples: Record<'dps' | 'damage', number[]>;
  actors: { slot: number; character: string; dps: number; hits: number; field: number }[];
  sources: { slot: number; ability_id: string; effect_id: string; dps: number }[];
};

const validNumber = (v: unknown): v is number =>
  typeof v === 'number' && Number.isFinite(v) && v >= 0;
const validCount = (v: unknown) => validNumber(v) && Number.isSafeInteger(v) && v > 0;
const isText = (v: unknown) => typeof v === 'string' && v.length > 0;
const digest = (v: unknown) => typeof v === 'string' && /^[a-f0-9]{64}$/.test(v);

export function validSummary(s: Summary) {
  return (
    s &&
    isText(s.key) &&
    isText(s.name) &&
    validCount(s.time) &&
    s.time <= 8.64e15 &&
    typeof s.first === 'string' &&
    /^(0|[1-9]\d{0,19})$/.test(s.first) &&
    validCount(s.count) &&
    BigInt(s.first) + BigInt(s.count) <= 1n << 64n &&
    digest(s.context) &&
    digest(s.engine) &&
    Array.isArray(s.team) &&
    s.team.length > 0 &&
    s.team.every(isText) &&
    validCount(s.targets) &&
    validCount(s.limit) &&
    typeof s.victory === 'boolean' &&
    validNumber(s.dps)
  );
}

export function eligible(result: TrialResult) {
  const { aggregate: g, trials, partial, samples, report } = result;
  return (
    !partial &&
    trials > 0 &&
    trials === g.requested &&
    trials === g.completed &&
    trials === samples.length &&
    g.quality === 'modeled' &&
    report.quality === 'modeled' &&
    g.game_dps_computed &&
    report.game_dps_computed &&
    !!g.metrics.dps.relative
  );
}

export function validateSnapshot(value: unknown, expected: Summary): Snapshot {
  const item = value as Snapshot;
  const metrics: Measurement[] = ['dps', 'damage', 'duration', 'hits'];
  if (
    !item ||
    !validSummary(expected) ||
    !sameObservation(item.summary, expected) ||
    !isText(item.source) ||
    item.means?.dps !== expected.dps ||
    !metrics.every((k) => validNumber(item.means[k])) ||
    !(['dps', 'damage'] as const).every(
      (k) =>
        Array.isArray(item.samples?.[k]) &&
        item.samples[k].length === expected.count &&
        item.samples[k].every(validNumber),
    ) ||
    item.means.duration === 0 ||
    !Array.isArray(item.actors) ||
    item.actors.length !== expected.team.length ||
    !item.actors.every(
      (x, i) =>
        x.slot === i &&
        x.character === expected.team[i] &&
        [x.dps, x.field, x.hits].every(validNumber),
    ) ||
    !Array.isArray(item.sources) ||
    !item.sources.every(
      (x) =>
        Number.isSafeInteger(x.slot) &&
        !!item.actors[x.slot] &&
        typeof x.ability_id === 'string' &&
        typeof x.effect_id === 'string' &&
        validNumber(x.dps),
    )
  ) {
    throw new Error('Invalid comparison record. Select another run.');
  }
  return item;
}

type RunSummary = Omit<Summary, 'key' | 'name' | 'time'>;

export function comparisonSummary(result: TrialResult, context: string): RunSummary {
  const { aggregate: g, samples, request, compiled } = result;
  if (!eligible(result))
    throw new Error(tr('Only complete runs with modeled relative DPS can be compared.'));
  const seed = BigInt(request.seed);
  if (samples.some((x, i) => BigInt(x.seed) !== seed + BigInt(i)))
    throw new Error(tr('Unexpected seed sequence.'));
  return {
    context,
    first: String(seed),
    count: samples.length,
    engine: compiled.engine_source_sha256,
    team: request.actors.map((x) => x.character_id),
    targets: request.targets.length,
    limit: request.relative_duration_us,
    victory: request.stop === 'victory',
    dps: g.metrics.dps.relative!.mean,
  };
}

export function snapshot(
  result: TrialResult,
  context: string,
  name: string,
  key: string,
  time: number,
): Snapshot {
  const { aggregate: g, samples, compiled } = result;
  const summary = { key, name, time, ...comparisonSummary(result, context) };
  const value: Snapshot = {
    summary,
    source: compiled.input.source,
    means: {
      dps: summary.dps,
      damage: g.metrics.damage.mean,
      hits: g.metrics.hits.mean,
      duration: g.metrics.duration.mean,
    },
    samples: { dps: samples.map((x) => x.dps.relative!), damage: samples.map((x) => x.damage) },
    actors: g.actors.map((x) => ({
      slot: x.slot,
      character: x.character_id,
      dps: x.dps.relative!.mean,
      hits: x.hits.mean,
      field: x.field.relative.mean,
    })),
    sources: g.sources.map((x) => ({
      slot: x.actor_index,
      ability_id: x.ability_id,
      effect_id: x.effect_id,
      dps: x.dps.relative!.mean,
    })),
  };
  return validateSnapshot(value, summary);
}

function seedRange(run: RunSummary) {
  if (!isText(run.first) || !validCount(run.count)) return '—';
  return run.count === 1
    ? run.first
    : run.first + '–' + (BigInt(run.first) + BigInt(run.count) - 1n);
}

export function mismatch(a: RunSummary, b: RunSummary): string | null {
  if (a.engine !== b.engine) return tr('Different engine versions');
  if (a.victory !== b.victory) return tr('Different stop conditions');
  if (a.limit !== b.limit)
    return tr('Different duration limits (A {0}, B {1})', duration(a.limit), duration(b.limit));
  if (!sameObservation(a.team, b.team)) return tr('Different team or slot order');
  if (a.targets !== b.targets)
    return tr('Different target counts (A {0}, B {1})', a.targets, b.targets);
  if (a.context !== b.context)
    return tr('Different targets, starting conditions or combat assumptions');
  if (a.count !== b.count || a.first !== b.first)
    return tr('Different seed ranges (A {0}, B {1})', seedRange(a), seedRange(b));
  return null;
}

export function contributions(a: Snapshot, b: Snapshot, compact: boolean) {
  const rows = new Map<
    string,
    { key: string; slot: number; ability_id: string; effect_id: string; a: number; b: number }
  >();
  function add(run: Snapshot, side: 'a' | 'b') {
    for (const { slot, ability_id, effect_id, dps } of run.sources) {
      const key = JSON.stringify([slot, ability_id, compact ? '' : effect_id]);
      const row = rows.get(key) ?? { key, slot, ability_id, effect_id, a: 0, b: 0 };
      row[side] += dps;
      rows.set(key, row);
    }
  }
  add(a, 'a');
  add(b, 'b');
  return [...rows.values()].sort((x, y) => Math.abs(y.b - y.a) - Math.abs(x.b - x.a) || y.b - x.b);
}
