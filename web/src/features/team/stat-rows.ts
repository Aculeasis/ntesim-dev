import { tr } from '../../domain/locale';
import { elements } from '../../domain/elements';
import type { ActorInspection } from '../../domain/contracts/script';
import type { Ratio } from '../../domain/contracts/scenario';
import { fraction, RATIONAL_PATTERN } from '../../domain/reports/statistics';
import { format } from '../../components/ui/format';

type Change = { direction: 'up' | 'down'; percent?: string };
export type StatRow = {
  icon: string;
  label: string;
  value: string;
  change?: Change;
};

// Compare the exact quantities before rounding. Only additive bonuses need a base of one.
function difference(value: Ratio, before: Ratio, bonus: boolean): Change | undefined {
  if (value === before) return;
  const [n, d] = value.split('/').map(BigInt);
  const [old, scale] = before.split('/').map(BigInt);
  const delta = n * scale - old * d;
  if (!delta) return;
  const change: Change = { direction: delta > 0n ? 'up' : 'down' };
  const base = (bonus ? old + scale : old) * d;
  if (old && base) {
    const magnitude = Math.abs(Number(delta) / Number(base)) * 100;
    change.percent =
      (delta > 0n ? '+' : '−') + (magnitude < 0.01 ? '<0.01' : format(magnitude, 2)) + '%';
  }
  return change;
}

/** Format engine fields only; derived values and contribution sums stay in Rust. */
export function statRows(actor: ActorInspection, comparison?: ActorInspection): StatRow[] {
  const baseline = comparison ?? actor;
  const s = actor.static_stats;
  const b = baseline.static_stats;
  const rows: StatRow[] = [];
  const integer = (icon: string, label: string, value = 0, old = 0, suffix = '') => {
    if (value || old)
      rows.push({
        icon,
        label,
        value: format(value) + suffix,
        change: difference(value + '/1', old + '/1', false),
      });
  };
  const ratio = (
    icon: string,
    label: string,
    current: Ratio | undefined,
    previous: Ratio | undefined,
    kind: 'number' | 'rate' | 'bonus' | 'multiplier' | 'charge' = 'number',
  ) => {
    const neutral = kind === 'multiplier' || kind === 'charge' ? 1n : 0n;
    const value = current ?? neutral + '/1';
    const match = RATIONAL_PATTERN.exec(value);
    if (!match) return;
    const change = difference(value, previous ?? neutral + '/1', kind === 'bonus');
    const offset = BigInt(match[1]) - neutral * BigInt(match[2]);
    if (!change && (kind === 'charge' ? offset <= 0n : offset === 0n)) return;
    const percent = kind === 'rate' || kind === 'bonus' || kind === 'charge';
    rows.push({
      icon,
      label,
      value: percent ? format(fraction(value) * 100, 2) + '%' : format(fraction(value), 3),
      change,
    });
  };
  integer('hp', tr('HP'), s.hp, b.hp);
  ratio('atk', tr('ATK'), s.atk, b.atk);
  integer('def', tr('DEF'), s.def, b.def);
  if (comparison) {
    integer('atk', tr('Base ATK'), s.base_atk, b.base_atk);
    integer('hp', tr('Base HP'), s.base_hp, b.base_hp);
    integer('def', tr('Base DEF'), s.base_def, b.base_def);
  }
  ratio('cr', tr('CRIT Rate'), s.crit_rate, b.crit_rate, 'rate');
  ratio('cd', tr('CRIT DMG'), s.crit_damage_bonus, b.crit_damage_bonus, 'bonus');
  ratio('dmg', tr('Universal DMG Bonus'), s.damage_bonus, b.damage_bonus, 'bonus');
  for (const [id, label] of elements)
    ratio(
      'dmg',
      tr('{0} DMG Bonus', tr(label)),
      s.elemental_bonuses?.[id],
      b.elemental_bonuses?.[id],
      'bonus',
    );
  ratio('heal', tr('Outgoing Healing Bonus'), s.healing_bonus, b.healing_bonus, 'bonus');
  ratio('shield', tr('Outgoing Shield Bonus'), s.shield_bonus, b.shield_bonus, 'bonus');
  ratio('dmg', tr('Mental DMG Bonus'), s.mental_damage_bonus, b.mental_damage_bonus, 'bonus');
  ratio('dmg', tr('Cycle Intensity'), s.cycle_intensity, b.cycle_intensity);
  ratio('dmg', tr('Break Intensity'), s.break_intensity, b.break_intensity);
  ratio(
    'dmg',
    tr('Break Efficiency Multiplier'),
    s.break_efficiency_multiplier,
    b.break_efficiency_multiplier,
    'multiplier',
  );
  ratio(
    'energy',
    tr('Charge Efficiency'),
    actor.charge_efficiency,
    baseline.charge_efficiency,
    'charge',
  );
  if (actor.initial_hp !== s.hp || baseline.initial_hp !== b.hp)
    integer('hp', tr('Starting HP'), actor.initial_hp, baseline.initial_hp);
  integer(
    'energy',
    tr('Starting Energy'),
    actor.initial_energy,
    baseline.initial_energy,
    ' / ' + actor.energy_capacity,
  );
  integer('dmg', tr('Starting Cycle'), actor.initial_cycle, baseline.initial_cycle);
  for (const [id, value] of Object.entries(actor.initial_resources))
    ratio('energy', tr('Initial') + ' ' + id, value, baseline.initial_resources[id]);
  return rows;
}
