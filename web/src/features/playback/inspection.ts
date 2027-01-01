import { fixed, tr } from '../../domain/locale';
import { format } from '../../components/ui/format';
import { CATALOG } from '../../domain/catalog';
import { elementLabels, resistanceChannels } from '../../domain/elements';
import { buffAt } from '../../domain/reports/timeline-fold';
import { display } from '../../domain/localization';
import { resourceLabel } from '../../domain/reports/resource-label';
import { resolveAbilityTitle } from '../../domain/reports/source-label';
import type { ActorShieldState, ActorState } from '../../domain/contracts/report';
import type {
  BuffCatalogEntry,
  BuffRecipient,
  EffectObservation,
} from '../../domain/contracts/timeline';
import { fraction, RATIONAL_PATTERN } from '../../domain/reports/statistics';
import type { Playback } from './usePlayback';

export function readable(id: string) {
  const key = id.replace(/^(cooldown|proc):/, '');
  const name = resolveAbilityTitle(key);
  if (name !== key) return name;
  return tr(
    key
      .replace(/[_.:]+/g, ' ')
      .replace(/\b(atk|hp|def|dmg|crit|res)\b/gi, (s) => s.toUpperCase())
      .replace(/\b[a-z]/g, (s) => s.toUpperCase()),
  );
}

export const percent = (ratio: string) => format(fraction(ratio) * 100, 2) + '%';
export function seconds(us: number | null) {
  if (us === null) return tr('Permanent');
  return us > 0 && us < 10000 ? '<' + fixed(0.01, 2) + tr('s') : format(us / 1e6, 2) + tr('s');
}

export function countdownSeconds(us: number | null) {
  if (us === null) return tr('Permanent');
  return fixed(Math.round(us / 10_000) / 100, 2) + tr('s');
}

type Countdown = { remainingUs: number | null };
type BonusTerm = { name: string; value: number; unit: string };
export type ActiveEffect = Countdown & {
  id: number | string;
  groupKey?: string;
  label: string;
  bonuses: string;
  terms?: BonusTerm[];
  condition?: string;
  durationLabel?: string;
};

export function byExpiry(a: Countdown, b: Countdown) {
  if (a.remainingUs === b.remainingUs) return 0;
  return (a.remainingUs ?? Infinity) - (b.remainingUs ?? Infinity);
}

// Wide balances can exceed Number's exponent range even at ordinary capacities.
function balance(value: unknown) {
  if (typeof value === 'number') return format(value);
  if (typeof value !== 'string') return;
  const match = RATIONAL_PATTERN.exec(value);
  if (!match) return;
  const n = BigInt(match[1]),
    d = BigInt(match[2]);
  const rounded = Number((n * 1000n + d / 2n) / d) / 1000;
  return n > 0n && rounded === 0 ? '<0.001' : format(rounded, 3);
}

export function resources(
  actor: Pick<ActorState, 'resources' | 'fractional_resources'>,
  counters: Record<string, string> = {},
) {
  const values = new Map<string, string>();
  for (const [id, pool] of Object.entries({ ...actor.resources, ...actor.fractional_resources })) {
    // Hotori's Timepiece already feeds the Energy meter.
    if (id === 'hotori.timepiece') continue;
    if (!pool || typeof pool !== 'object' || !('current' in pool)) continue;
    const value = balance(pool.current);
    const label = resourceLabel(id) ?? readable(id.split('.').at(-1)!);
    if (value !== undefined) values.set(label, value);
  }
  for (const [key, amount] of Object.entries(counters)) {
    const value = balance(amount);
    if (value !== undefined) values.set(resourceLabel(key) ?? readable(key), value);
  }
  return [...values];
}

export type Snapshot = Playback['state']['snapshot'];
function modifierName(key: string) {
  const names: Record<string, string> = {
    atk_percent: 'Base ATK',
    def_percent: 'Base DEF',
    charge_efficiency: 'Charge efficiency',
    crit_rate_bonus: 'CRIT Rate',
    crit_damage_bonus: 'CRIT DMG',
    damage_bonus: 'DMG Bonus',
    defense_ignore: 'DEF ignore',
    resistance_ignore: 'RES ignore',
  };
  if (names[key]) return tr(names[key]);
  const match =
    /^(damage_bonus|resistance_reduction):(?:ECharacterElementType::CHARACTER_ELEMENT_TYPE_)?([A-Z]+)$/.exec(
      key,
    );
  if (!match || !elementLabels[match[2]]) return readable(key);
  return (
    tr(elementLabels[match[2]]) +
    (match[1] === 'damage_bonus' ? ' ' + tr('DMG Bonus') : ' ' + tr('RES reduction'))
  );
}

function bonusTerms(modifiers: Record<string, string>, stacks = 1) {
  // Short and qualified aliases describe the same channel, not two bonuses.
  const entries = Object.entries(modifiers).map(
    ([key, ratio]) =>
      [
        key.replace('ECharacterElementType::CHARACTER_ELEMENT_TYPE_', ''),
        fraction(ratio) * stacks,
      ] as const,
  );
  const channels = ['PHYSICAL', ...resistanceChannels.map(([key]) => key)];
  const all = entries.find(([key]) => key === 'resistance_reduction:PHYSICAL')?.[1];
  const allRes =
    all !== undefined &&
    channels.every((channel) => {
      const values = entries.filter(([key]) => key === 'resistance_reduction:' + channel);
      return values.length > 0 && values.every(([, value]) => value === all);
    });
  const terms = new Map<string, BonusTerm>();
  if (allRes) terms.set('all', { name: tr('All RES reduction'), value: all * 100, unit: '%' });
  for (const [key, total] of entries) {
    if (allRes && channels.some((channel) => key === 'resistance_reduction:' + channel)) continue;
    const flat = /(_add|_flat|_intensity)$/.test(key);
    terms.set(key, {
      name: modifierName(key),
      value: flat ? total : total * 100,
      unit: flat ? '' : '%',
    });
  }
  return [...terms.values()];
}

const effectConditions: Record<NonNullable<EffectObservation['condition']>, string> = {
  warrant_owner: 'Owner only, against this target',
  warrant_single: 'Owner only, against this target; A5 active with one owned Warrant',
  bit_game_front: 'While the on-field Psyche bonus is active',
};

function describeBonuses(terms: BonusTerm[], rule?: EffectObservation['condition']) {
  const condition = rule ? tr(effectConditions[rule]) : undefined;
  const labels = terms.map(({ name, value, unit }) => name + ' ' + format(value, 2) + unit);
  if (condition) labels.push(condition);
  return { terms, condition, bonuses: labels.join(' · ') };
}

function observedEffectName(id: string) {
  if (id.startsWith('weapon:')) return CATALOG.weapons[id.toLowerCase()] ?? readable(id);
  if (id === 'daffodil.insight_eyes') return tr('Insight Eyes');
  if (id === 'baicang.etd4') return tr('Baicang ETD-4 passive');
  if (id === 'devils_blood_curse.4_piece') return tr("Devil's Blood: Curse · 4-piece");
  return readable(id);
}

export function effects(model: Playback['model'], state: Snapshot, slot: number, target: boolean) {
  let expired = false;
  // Scope expansion to the inspected recipient. Catalog IDs already include source and modifiers.
  const groupKey = (definition: number | string, stacks: number, detail?: EffectObservation) =>
    JSON.stringify([
      target,
      slot,
      definition,
      stacks,
      detail?.id,
      detail?.modifiers,
      detail?.condition,
    ]);
  const applies = (r: BuffRecipient, owner: number) =>
    r.type === 'specific_target'
      ? target && String(r.target) === String(slot)
      : !target &&
        (r.type === 'team_all' ||
          (r.type === 'specific_actor'
            ? r.target
            : r.type === 'active_actor'
              ? state.active
              : owner) === slot);
  const observations = state.native.inspection.flatMap((entry) =>
    (entry.effects ?? []).map((effect, index) => ({ effect, owner: entry.slot, index })),
  );
  const supplements = new Map(
    observations
      .filter(({ effect }) => effect.buff_instance_id !== null)
      .map(({ effect }) => [effect.buff_instance_id!, effect]),
  );
  const recorded: (Countdown & {
    modifiers: BuffCatalogEntry['stat_modifiers'];
    stacks: number;
  })[] = [];
  const active: ActiveEffect[] = state.native.buffs.flatMap((ref) => {
    const def = model.report.buff_catalog![ref.buff_def_id];
    if (
      !applies(def.recipient, def.owner_actor) ||
      (def.source_lifetime === 'while_alive' && !state.native.actors[def.owner_actor].hp)
    )
      return [];
    const now = model.clocks.elapsedAt(def.clock_basis, state.time);
    // Stats stay at the recorded boundary even if the cursor crosses an expiry in an idle gap.
    recorded.push({
      modifiers: def.stat_modifiers,
      stacks: ref.stacks,
      remainingUs: ref.duration.kind === 'timed' ? ref.duration.expires_at_us - now : null,
    });
    const current = buffAt(ref, def, now);
    if (current !== ref) expired = true;
    if (!current) return [];
    const left = current.duration.kind === 'timed' ? current.duration.expires_at_us - now : null;
    const actor = display.actor(def.owner_actor, state.native.actors);
    const name = readable(def.id);
    const label = name.toLowerCase().startsWith(actor.toLowerCase() + ' ')
      ? name
      : actor + ' · ' + name;
    const extra = supplements.get(ref.instance_id);
    const terms = bonusTerms(def.stat_modifiers, current.stacks);
    if (extra) terms.push(...bonusTerms(extra.modifiers, current.stacks / ref.stacks));
    return [
      {
        id: ref.instance_id,
        groupKey: groupKey(ref.buff_def_id, current.stacks, extra),
        label: label + (current.stacks > 1 ? ' ×' + current.stacks : ''),
        ...describeBonuses(terms, extra?.condition),
        remainingUs: left,
      },
    ];
  });
  for (const { effect, owner, index } of observations) {
    if (effect.buff_instance_id !== null || !applies(effect.recipient, owner)) continue;
    const left =
      effect.expires_at_us === null
        ? null
        : effect.expires_at_us - model.clocks.elapsedAt(effect.clock_basis, state.time);
    if (left !== null && left <= 0) {
      expired = true;
      continue;
    }
    const actor = display.actor(owner, state.native.actors);
    const name = observedEffectName(effect.id);
    active.push({
      id: `observed:${owner}:${index}`,
      groupKey: groupKey(`observed:${owner}`, 1, effect),
      durationLabel: effect.id === 'chiz.b4_hoarding' ? tr('While on field') : undefined,
      label: name.toLowerCase().startsWith(actor.toLowerCase() + ' ') ? name : actor + ' · ' + name,
      ...describeBonuses(bonusTerms(effect.modifiers), effect.condition),
      remainingUs: left,
    });
  }
  recorded.sort(byExpiry);
  function parts(key: string, scale = 1) {
    const values: number[] = [];
    for (const { modifiers, stacks } of recorded) {
      const ratio = modifiers[key];
      if (ratio) values.push(fraction(ratio) * stacks * scale);
    }
    return values;
  }
  return { active, expired, parts };
}

export function shieldRemaining(
  shield: ActorShieldState,
  model: Playback['model'],
  state: Snapshot,
) {
  return model.clocks.projectedRemaining(
    shield.clock_basis,
    shield.expires_at_us,
    state.native.time_us,
    state.time,
  );
}

export function activeTimers(model: Playback['model'], state: Snapshot, owner: number | null) {
  return state.native.timers
    .flatMap((timer) => {
      const def = model.report.timer_catalog![timer.timer_def_id];
      if (def.owner !== owner) return [];
      const left = timer.expires_at_us - model.clocks.elapsedAt(def.clock_basis, state.time);
      return left > 0 ? [{ key: def.key, remainingUs: left }] : [];
    })
    .sort(byExpiry);
}
