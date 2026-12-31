import type { DamageCalculation, HitReceipt } from '../../domain/contracts/hit';
import type { ScenarioReport } from '../../domain/contracts/report';
import { elementLabels } from '../../domain/elements';
import { fixed, tr } from '../../domain/locale';
import { fraction } from '../../domain/reports/statistics';
import { format } from '../../components/ui/format';
import { percent } from './inspection';

export type Factor = {
  label: string;
  value: string;
  parts?: [string, string][];
};

function multiplier(raw: string) {
  const value = fraction(raw);
  return '×' + (Math.round(value * 100) / 100 === value ? fixed(value, 2) : format(value, 4));
}
const amount = (raw: string) => format(fraction(raw), 3);

function scalingLabel(hit: HitReceipt) {
  switch (hit.scaling_stat) {
    case 'atk':
      return tr('ATK');
    case 'base_atk':
      return tr('Base ATK');
    case 'def':
      return tr('Scaling DEF');
    case 'hp':
      return tr('HP');
    default:
      return tr('Scaling base');
  }
}

function bonusParts(
  hit: HitReceipt,
  report: ScenarioReport,
  bonus: NonNullable<DamageCalculation['bonus']>,
) {
  const element = report.metadata_catalog?.[hit.metadata_id].packet.element?.toUpperCase();
  const sources: [string, string | undefined][] = [
    [tr('General'), hit.static_general_damage_bonus],
    [
      element && elementLabels[element] ? tr(elementLabels[element]) : tr('Elemental'),
      hit.static_element_damage_bonus,
    ],
    [tr('Mental'), hit.static_mental_damage_bonus],
    [tr('Authored modifiers'), bonus.authored],
    [tr('Team'), bonus.team],
    [tr('Character'), bonus.character],
    [tr('Equipment'), bonus.equipment],
    [tr('Reaction'), bonus.reaction],
    [tr('Active effects'), bonus.buffs],
  ];
  return sources.flatMap(([label, raw]): [string, string][] =>
    raw && raw !== '0/1' ? [[label, '+' + percent(raw)]] : [],
  );
}

export function damageFactors(
  hit: HitReceipt,
  report: ScenarioReport,
  calc: DamageCalculation | null,
): Factor[] {
  if (!calc) {
    const contribution = hit.break_contribution;
    if (!contribution) return [];
    return [
      { label: tr('Base Break'), value: amount(contribution.base_break) },
      { label: tr('Capacity'), value: amount(contribution.original_capacity) },
      { label: tr('Intensity'), value: amount(contribution.intensity) },
      { label: tr('Break bonus'), value: percent(contribution.bonus) },
      { label: tr('DEF ignore'), value: percent(contribution.defense_ignore) },
      { label: tr('DEF'), value: tr('Unavailable') },
      { label: tr('RES'), value: tr('Unavailable') },
    ];
  }
  const factors: Factor[] = [
    {
      label: calc.replacement_base ? tr('Replacement base') : scalingLabel(hit),
      value: amount(calc.stat),
    },
  ];
  if (!calc.replacement_base) factors.push({ label: tr('Multiplier'), value: percent(calc.ratio) });
  if (calc.bonus) {
    factors.push(
      {
        label: tr('DMG Bonus'),
        value: '+' + percent(calc.bonus.total),
        parts: bonusParts(hit, report, calc.bonus),
      },
      { label: tr('CRIT'), value: multiplier(calc.crit_factor) },
    );
  }
  if (calc.defense_factor)
    factors.push({
      label: tr('DEF'),
      value: multiplier(calc.defense_factor),
      parts: [
        [tr('Target DEF'), amount(calc.target_defense)],
        [tr('DEF ignore'), percent(calc.defense_ignore)],
      ],
    });
  if (calc.resistance_factor)
    factors.push({
      label: tr('RES'),
      value: multiplier(calc.resistance_factor),
      parts: [
        [tr('Target RES'), percent(calc.target_resistance)],
        [tr('RES reduction'), percent(calc.resistance_reduction)],
      ],
    });
  if (calc.final_multiplier !== '1/1')
    factors.push({ label: tr('Final multiplier'), value: multiplier(calc.final_multiplier) });
  if (calc.special_multiplier !== '1/1')
    factors.push({ label: tr('Special multiplier'), value: multiplier(calc.special_multiplier) });
  return factors;
}
