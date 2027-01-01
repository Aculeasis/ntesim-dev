import { fixed, msg, tr } from '../../domain/locale';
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
  TargetReason,
} from '../../domain/contracts/timeline';
import { fraction, RATIONAL_PATTERN } from '../../domain/reports/statistics';
import type { Playback } from './usePlayback';

export function readable(id: string) {
  if (/^ntesim\.daffodil\.insight\.target:\d+$/.test(id)) return tr('Insight');
  if (/^ntesim\.daffodil\.broken_chaos\.target:\d+$/.test(id)) return tr('R6 · Broken');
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
  if (us === null || (us > 0 && us < 10000)) return seconds(us);
  return fixed(Math.round(us / 10_000) / 100, 2) + tr('s');
}

type Countdown = { remainingUs: number | null };
export type TargetBonus = Countdown & { benefit: string; reason: string };
type BonusTerm = { name: string; value: number; unit: string };
export type ActiveEffect = Countdown & {
  id: number | string;
  groupKey?: string;
  label: string;
  bonuses: string;
  terms?: BonusTerm[];
  condition?: string;
  durationLabel?: string;
  targetBonus?: TargetBonus;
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
    atk_percent: msg('Base ATK'),
    def_percent: msg('Base DEF'),
    charge_efficiency: msg('Charge efficiency'),
    crit_rate_bonus: msg('CRIT Rate'),
    crit_damage_bonus: msg('CRIT DMG'),
    damage_bonus: msg('DMG Bonus'),
    defense_ignore: msg('DEF ignore'),
    resistance_ignore: msg('RES ignore'),
    'diabolos.chaos_res_ignore': msg('Chaos RES ignore'),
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

const effectConditions: Record<Extract<EffectObservation['condition'], string>, string> = {
  warrant_owner: msg('Owner only, against this target'),
  warrant_single: msg('Owner only, against this target; A5 active with one owned Warrant'),
  bit_game_front: msg('While the on-field Psyche bonus is active'),
};

function describeBonuses(terms: BonusTerm[], rule?: EffectObservation['condition']) {
  const condition = typeof rule === 'string' ? tr(effectConditions[rule]) : undefined;
  const labels = terms.map(({ name, value, unit }) => name + ' ' + format(value, 2) + unit);
  if (condition) labels.push(condition);
  return { terms, condition, bonuses: labels.join(' · ') };
}

function observedEffectName(id: string) {
  if (id.startsWith('weapon:')) return CATALOG.weapons[id.toLowerCase()] ?? readable(id);
  if (id === 'daffodil.insight_eyes') return tr('Insight Eyes');
  if (id === 'daffodil.a6') return tr('A6');
  if (id === 'diabolos.4_piece') return tr('Diabolos · 4-piece');
  if (id === 'baicang.etd4') return tr('Baicang ETD-4 passive');
  if (id === 'devils_blood_curse.4_piece') return tr("Devil's Blood: Curse · 4-piece");
  return readable(id);
}

function durationLabel(effect: EffectObservation) {
  if (effect.id === 'chiz.b4_hoarding') return tr('While on field');
  if (effect.id === 'jiuyuan.a1_rose_pact') return tr('While Rose Pact is active');
  if (effect.id.toLowerCase() === 'weapon:fork_wuhuakuang')
    return effect.modifiers.atk_percent ? tr('HP ≥ 50%') : tr('HP < 50%');
}

const targetConditions: Record<Extract<TargetReason, string>, string> = {
  rose_pact: msg('Rose Pact'),
  nova: msg('Nova'),
  talisman_boss: msg('Commander Tiger Talisman · Boss'),
  linked: msg('Black Tome link'),
  remora: msg('Remora'),
  stain: msg('Stain'),
  broken: msg('Broken'),
  boss: msg('Boss'),
  non_boss: msg('Non-boss'),
  below_half_hp: msg('Target HP < 50%'),
  at_least_half_hp: msg('Target HP ≥ 50%'),
  at_most_forty_percent_hp: msg('Target HP ≤ 40%'),
};

function describeTargetBonus(
  effect: EffectObservation,
  rule: Exclude<TargetReason, { debuff: number }>,
  remainingUs: number | null,
  marked: number,
): TargetBonus {
  const [[key, value]] = Object.entries(effect.modifiers);
  const element = elementLabels[key.split(':')[1]];
  const channel = element ? tr(element) + ' ' + tr('DMG') : tr('DMG');
  return {
    benefit:
      '+' +
      percent(
        typeof rule === 'object' && marked === 1 ? rule.fang_thrust.single_damage_bonus : value,
      ) +
      ' ' +
      channel,
    reason:
      typeof rule === 'string'
        ? tr(targetConditions[rule])
        : tr('Fang Thrust · {0} marked', marked),
    remainingUs,
  };
}

function targetCondition(effect: EffectObservation) {
  const rule = effect.condition;
  return rule && typeof rule === 'object' && 'against' in rule ? rule.against : undefined;
}

function warrant(effect: EffectObservation) {
  const rule = effect.condition;
  return (
    rule === 'warrant_owner' ||
    rule === 'warrant_single' ||
    (rule !== null && typeof rule === 'object' && 'warrant_single_after' in rule)
  );
}

function supplementAt(effect: EffectObservation, now: number): EffectObservation {
  const rule = effect.condition;
  if (!rule || typeof rule !== 'object' || !('warrant_single_after' in rule)) return effect;
  const { at_us, damage_bonus } = rule.warrant_single_after;
  return now < at_us
    ? { ...effect, condition: 'warrant_owner' }
    : { ...effect, condition: 'warrant_single', modifiers: { ...effect.modifiers, damage_bonus } };
}

export function hasTargetBonus(effect: EffectObservation) {
  return warrant(effect) || !!targetCondition(effect);
}

// All target rows use the same immutable snapshot. Partition once, before expanding recipients.
function partitionEffects(inspection: Snapshot['native']['inspection']) {
  const observations: { effect: EffectObservation; owner: number; index: number }[] = [];
  const supplements = new Map<number, EffectObservation>();
  for (const entry of inspection)
    entry.effects?.forEach((effect, index) => {
      if (targetCondition(effect)) return;
      if (effect.buff_instance_id !== null) supplements.set(effect.buff_instance_id, effect);
      else observations.push({ effect, owner: entry.slot, index });
    });
  return { observations, supplements };
}
const partitions = new WeakMap<
  Snapshot['native']['inspection'],
  ReturnType<typeof partitionEffects>
>();

export function effects(
  model: Playback['model'],
  state: Snapshot,
  slot: number,
  target: boolean,
  against: number | null = 0,
) {
  let expired = false;
  let diabolosPowered = false;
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
  const inspection = state.native.inspection;
  let partition = partitions.get(inspection);
  if (!partition) {
    partition = partitionEffects(inspection);
    partitions.set(inspection, partition);
  }
  const { observations, supplements } = partition;
  const recorded: (Countdown & {
    modifiers: BuffCatalogEntry['stat_modifiers'];
    stacks: number;
  })[] = [];
  const active = state.native.buffs.flatMap<ActiveEffect>((ref) => {
    const def = model.report.buff_catalog![ref.buff_def_id];
    if (def.source_lifetime === 'while_alive' && !state.native.actors[def.owner_actor].hp)
      return [];
    const linked = supplements.get(ref.instance_id);
    const direct = applies(def.recipient, def.owner_actor);
    if (
      !direct &&
      (target ||
        against === null ||
        def.owner_actor !== slot ||
        !linked ||
        !warrant(linked) ||
        def.recipient.type !== 'specific_target' ||
        Number(def.recipient.target) !== against)
    )
      return [];
    const now = model.clocks.elapsedAt(def.clock_basis, state.time);
    const extra = linked && supplementAt(linked, now);
    const current = buffAt(ref, def, now);
    if (!direct && extra) {
      if (!current) return [];
      const remainingUs =
        current.duration.kind === 'timed' ? current.duration.expires_at_us - now : null;
      const { damage_bonus, defense_ignore } = extra.modifiers;
      const benefit =
        '+' +
        percent(damage_bonus) +
        ' ' +
        tr('DMG') +
        (defense_ignore ? ' · ' + percent(defense_ignore) + ' ' + tr('DEF ignore') : '');
      const reason =
        extra.condition === 'warrant_single' ? tr('A5 · Single Warrant') : tr('Marked target');
      return [
        {
          id: ref.instance_id,
          label: observedEffectName(extra.id),
          bonuses: '',
          remainingUs,
          targetBonus: { benefit, reason, remainingUs },
        },
      ];
    }
    // Stats stay at the recorded boundary even if the cursor crosses an expiry in an idle gap.
    recorded.push({
      modifiers: def.stat_modifiers,
      stacks: ref.stacks,
      remainingUs: ref.duration.kind === 'timed' ? ref.duration.expires_at_us - now : null,
    });
    if (current !== ref) expired = true;
    if (!current) return [];
    if (def.id === 'diabolos.reaction_window') diabolosPowered = true;
    const left =
      current.duration.kind === 'timed'
        ? Math.min(current.duration.expires_at_us, extra?.expires_at_us ?? Infinity) - now
        : null;
    if (left !== null && left <= 0) return [];
    const actor = display.actor(def.owner_actor, state.native.actors);
    if (def.id === 'tiger_tally.arc_boss_damage_up') {
      // Arc locks reactivation even against ordinary targets. The weapon row
      // already carries its timer when the selected target qualifies.
      if (
        inspection[slot].effects?.some((effect) => {
          const pair = targetCondition(effect);
          return pair?.reason === 'talisman_boss' && pair.target_index === against;
        })
      )
        return [];
      const opponent = against === null ? undefined : state.native.targets[against];
      const bonus = def.stat_modifiers.tiger_tally_boss_damage_bonus;
      return [
        {
          id: ref.instance_id,
          label: actor + ' · ' + tr('Commander Tiger Talisman'),
          bonuses: '',
          remainingUs: left,
          targetBonus:
            opponent?.is_boss && opponent.hp_current > 0 && bonus
              ? {
                  benefit: '+' + percent(bonus) + ' ' + tr('DMG'),
                  reason: tr('Boss'),
                  remainingUs: left,
                }
              : undefined,
        },
      ];
    }
    const name = readable(def.id);
    const label =
      def.id === 'kite.redirect_skill_atk_up'
        ? observedEffectName(def.source)
        : name.toLowerCase().startsWith(actor.toLowerCase() + ' ')
          ? name
          : actor + ' · ' + name;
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
  const personal = new Map<string, ActiveEffect>();
  const remaining = (effect: EffectObservation) =>
    effect.expires_at_us === null
      ? null
      : effect.expires_at_us - model.clocks.elapsedAt(effect.clock_basis, state.time);
  for (const { effect, owner, index } of observations) {
    if (!applies(effect.recipient, owner)) continue;
    if (effect.id === 'diabolos.4_piece' && diabolosPowered) continue;
    const left = remaining(effect);
    if (left !== null && left <= 0) {
      expired = true;
      continue;
    }
    const rating = effect.id === 'exe.a2_rating' && personal.get(effect.id);
    if (rating && rating.terms?.length) {
      rating.terms[0].value += fraction(effect.modifiers.atk_percent) * 100;
      Object.assign(rating, describeBonuses(rating.terms));
      if (left !== null && left < (rating.remainingUs ?? Infinity)) rating.remainingUs = left;
      continue;
    }
    const actor = display.actor(owner, state.native.actors);
    const name = observedEffectName(effect.id);
    const row: ActiveEffect = {
      id: `observed:${owner}:${index}`,
      groupKey: groupKey(`observed:${owner}`, 1, effect),
      durationLabel: durationLabel(effect),
      label: name.toLowerCase().startsWith(actor.toLowerCase() + ' ') ? name : actor + ' · ' + name,
      ...describeBonuses(bonusTerms(effect.modifiers), effect.condition),
      remainingUs: left,
    };
    active.push(row);
    if (owner === slot && effect.recipient.type === 'self_actor') personal.set(effect.id, row);
  }
  // Resolve links after both managed and observed sources, regardless of report order.
  if (!target && against !== null) {
    let debuffs = 0;
    let damage = 0;
    let debuffRow: ActiveEffect | undefined;
    const own = inspection[slot].effects ?? [];
    for (const effect of own) {
      const pair = targetCondition(effect);
      if (!pair || pair.target_index !== against) continue;
      const left = remaining(effect);
      if (left !== null && left <= 0) continue;
      if (typeof pair.reason === 'object' && 'debuff' in pair.reason) {
        // Rust emits one contribution per counted status, each with its own deadline.
        if (!debuffRow) {
          debuffRow = {
            id: effect.id,
            label: observedEffectName(effect.id),
            bonuses: '',
            remainingUs: left,
          };
          active.push(debuffRow);
        }
        damage += fraction(effect.modifiers.damage_bonus);
        debuffs++;
        if (left !== null && left < (debuffRow.remainingUs ?? Infinity))
          debuffRow.remainingUs = left;
        debuffRow.targetBonus = {
          benefit: '+' + format(damage * 100, 2) + '% ' + tr('DMG'),
          reason: debuffs === 1 ? tr('1 debuff') : tr('{0} debuffs', debuffs),
          remainingUs: debuffRow.remainingUs,
        };
        continue;
      }
      const source =
        effect.buff_instance_id === null
          ? personal.get(effect.id)
          : active.find((item) => item.id === effect.buff_instance_id);
      const marked =
        typeof pair.reason === 'object'
          ? own.filter((mark) => mark.id === effect.id && (remaining(mark) ?? Infinity) > 0).length
          : 0;
      const targetBonus = describeTargetBonus(effect, pair.reason, left, marked);
      if (source) {
        source.targetBonus = targetBonus;
        source.groupKey = undefined;
      } else if (effect.buff_instance_id === null) {
        active.push({
          id: `against:${slot}:${effect.id}`,
          label: observedEffectName(effect.id),
          bonuses: '',
          remainingUs: left,
          targetBonus,
        });
      }
    }
  }
  recorded.sort(byExpiry);
  function parts(key: string, scale = 1) {
    const values: number[] = [];
    for (const { modifiers, stacks } of recorded) {
      const ratio = modifiers[key];
      if (ratio) values.push(fraction(ratio) * stacks * scale);
    }
    // At the recorded boundary, personal elemental bonuses come from
    // weapon_element_bonus. Team passives like Blessing have no managed buff.
    if (!target && key.startsWith('damage_bonus:')) {
      for (const { effect } of observations) {
        if (effect.recipient.type !== 'team_all') continue;
        const ratio = effect.modifiers[key];
        if (ratio) values.push(fraction(ratio) * scale);
      }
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
