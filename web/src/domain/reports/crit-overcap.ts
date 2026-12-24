import type { HitReceipt, PacketMetadataReceipt, ScenarioReport } from '../contracts/report';
import type { ScenarioRequest } from '../contracts/scenario';
import type { ActorAggregate } from '../contracts/trials';
import { exactFraction, gcd } from './validation-support';

function invalid(): never {
  throw new Error('Invalid simulation report data for CRIT Rate above 100%.');
}

type Fraction = ReturnType<typeof exactFraction>;
// A settled CRIT Rate has unsigned 64-bit components, unlike pooled fractions.
const maxRateComponent = (1n << 64n) - 1n;
const maxExcess = Number(maxRateComponent - 1n);
const zero = { numerator: 0n, denominator: 1n };
const asText = (f: Fraction) => `${f.numerator}/${f.denominator}`;
const asNumber = (f: Fraction) => Number(f.numerator) / Number(f.denominator);
const less = (a: Fraction, b: Fraction) =>
  a.numerator * b.denominator < b.numerator * a.denominator;

function add(a: Fraction, b: Fraction) {
  const n = a.numerator * b.denominator + b.numerator * a.denominator;
  const d = a.denominator * b.denominator;
  const divisor = gcd(n, d);
  const sum = { numerator: n / divisor, denominator: d / divisor };
  if (sum.numerator >= 1n << 128n || sum.denominator >= 1n << 128n) invalid();
  return sum;
}

function counter(value: unknown) {
  if (typeof value === 'number' && Number.isSafeInteger(value) && value >= 0) return BigInt(value);
  if (typeof value === 'string' && /^(0|[1-9]\d{0,38})$/.test(value)) return BigInt(value);
  return invalid();
}

export function relaxedCritEnabled(flag: unknown = false): boolean {
  if (typeof flag !== 'boolean') invalid();
  return flag;
}

export function createCritValidator(request: ScenarioRequest, report: ScenarioReport) {
  const rows = report.crit_overcap;
  if (!relaxedCritEnabled(request.relaxed_crit)) {
    if (rows !== undefined) invalid();
    return;
  }
  if (
    request.action_admission_order !== 'after_settled_events' ||
    !request.stochastic_crit ||
    !Array.isArray(rows) ||
    rows.length !== request.actors.length
  )
    invalid();

  const { eligible_effects: byActor, actor_sequences: sequences } = request.stochastic_crit;
  if ([byActor, sequences].some((map) => !map || typeof map !== 'object' || Array.isArray(map)))
    invalid();
  const owners = Object.keys(byActor);
  if (!owners.length || owners.length !== Object.keys(sequences).length) invalid();
  for (const owner of owners) {
    const effects = byActor[owner];
    if (
      !Object.hasOwn(sequences, owner) ||
      !request.actors.some((actor) => actor.character_id === owner) ||
      !Array.isArray(effects) ||
      !effects.length ||
      effects.some((effect) => typeof effect !== 'string' || !effect.trim())
    )
      invalid();
  }

  const slots = request.actors.map(({ character_id }) => {
    const effects = Object.hasOwn(byActor, character_id) ? byActor[character_id] : [];
    return {
      effects,
      hits: 0,
      damage: 0n,
      eligible: 0,
      possible: 0,
      over: 0,
      overDamage: 0n,
      min: zero,
      max: zero,
      total: zero,
    };
  });
  return {
    record(hit: HitReceipt, packet: PacketMetadataReceipt, rounded: bigint) {
      const slot = slots[hit.actor_index];
      slot.hits++;
      slot.damage += rounded;
      if (
        packet.fixed_crit_rate != null ||
        packet.damage_kind === 'true' ||
        !(slot.effects.includes('*') || slot.effects.includes(packet.damage_effect_id))
      )
        return;
      const { numerator, denominator } = exactFraction(hit.crit_rate);
      if (numerator < 0n || numerator > maxRateComponent || denominator > maxRateComponent)
        invalid();
      if (numerator >= denominator && hit.critical !== true) invalid();
      // A zero rate can also represent an owner-resolved noncritical packet.
      slot.possible++;
      if (numerator > 0n) slot.eligible++;
      if (numerator <= denominator) return;
      const excess = { numerator: numerator - denominator, denominator };
      if (!slot.over || less(excess, slot.min)) slot.min = excess;
      if (less(slot.max, excess)) slot.max = excess;
      slot.total = add(slot.total, excess);
      slot.over++;
      slot.overDamage += rounded;
    },
    finish(): FirstTrial[] {
      return slots.map((slot, i) => {
        const row = rows[i];
        if (
          !row ||
          !Number.isSafeInteger(row.eligible_hits) ||
          row.eligible_hits < slot.eligible ||
          row.eligible_hits > slot.possible ||
          row.over_hits !== slot.over ||
          counter(row.over_damage) !== slot.overDamage ||
          row.min_excess !== asText(slot.min) ||
          row.max_excess !== asText(slot.max) ||
          row.total_excess !== asText(slot.total)
        )
          invalid();
        return {
          hits: slot.hits,
          damage: Number(slot.damage),
          eligible: row.eligible_hits,
          over: slot.over,
          overDamage: Number(slot.overDamage),
          min: asNumber(slot.min),
          max: asNumber(slot.max),
          total: asNumber(slot.total),
        };
      });
    },
  };
}

interface FirstTrial {
  hits: number;
  damage: number;
  eligible: number;
  over: number;
  overDamage: number;
  min: number;
  max: number;
  total: number;
}

// Only the first completed trial has retained receipts. Bound the other trials
// by the remaining actor hits and damage, without assuming identical rotations.
export function validateCritSummary(actor: ActorAggregate, completed: number, first?: FirstTrial) {
  const stats = actor.crit_overcap;
  if (!first) {
    if (stats !== undefined) invalid();
    return;
  }
  const hits = Math.round(actor.hits.mean * completed);
  const damage = actor.damage.mean * completed;
  const tolerance = 1e-12;
  if (
    actor.hits.count !== completed ||
    actor.damage.count !== completed ||
    !Number.isSafeInteger(hits) ||
    hits < first.hits ||
    Math.abs(actor.hits.mean * completed - hits) > tolerance * hits ||
    first.hits < actor.hits.min ||
    first.hits > actor.hits.max ||
    actor.hits.mean < actor.hits.min ||
    actor.hits.mean > actor.hits.max ||
    !Number.isFinite(damage) ||
    damage < first.damage * (1 - tolerance) ||
    (completed === 1 && (hits !== first.hits || damage !== first.damage))
  )
    invalid();
  if (stats === undefined) {
    if (first.over) invalid();
    return;
  }
  if (!stats) invalid();
  const {
    eligible_hits: eligible,
    over_hits: over,
    damage_share: share,
    min_excess: min,
    mean_excess: mean,
    max_excess: max,
  } = stats;
  const extra = over - first.over;
  // Rust converts the pooled fraction to f64 before dividing by the hit count.
  const rounding = 4 * Number.EPSILON;
  if (
    !Number.isSafeInteger(eligible) ||
    !Number.isSafeInteger(over) ||
    over <= 0 ||
    extra < 0 ||
    extra > eligible - first.eligible ||
    eligible - first.eligible > hits - first.hits ||
    ![share, min, mean, max].every(Number.isFinite) ||
    share < 0 ||
    share > 1 ||
    min < 1 / maxExcess ||
    max > maxExcess ||
    max < min ||
    mean < min * (1 - rounding) ||
    mean > max * (1 + rounding) ||
    (first.over && (min > first.min || max < first.max)) ||
    (!extra && (min !== first.min || max !== first.max || mean !== first.total / over))
  )
    invalid();

  if (completed === 1) {
    const expected = damage ? first.overDamage / damage : 0;
    if (Math.abs(share - expected) > tolerance * expected) invalid();
    return;
  }
  // A u64 excess times a safe hit count stays finite. Each new extremum
  // must occur at least once among the additional hits.
  const newMin = !first.over || min < first.min;
  const newMax = !first.over || max > first.max;
  const least = first.total + (newMax ? max + (extra - 1) * min : extra * min);
  const most = first.total + (newMin ? min + (extra - 1) * max : extra * max);
  if (mean * over < least * (1 - tolerance) || mean * over > most * (1 + tolerance)) invalid();

  const remaining = damage - first.damage;
  const lower = first.overDamage + (extra === hits - first.hits ? remaining : 0);
  const upper = first.overDamage + (extra ? remaining : 0);
  if (
    (!damage && share !== 0) ||
    (first.overDamage > 0 && share === 0) ||
    share * damage < lower - tolerance * damage ||
    share * damage > upper + tolerance * damage
  )
    invalid();
}
