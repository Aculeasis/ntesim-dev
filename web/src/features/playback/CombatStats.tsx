import { tr } from '../../domain/locale';
import { format } from '../../components/ui/format';
import { Tooltip } from '../../components/ui/Tooltip';
import { CATALOG } from '../../domain/catalog';
import type { Actor } from '../../domain/contracts/scenario';
import type { CombatInspection } from '../../domain/contracts/timeline';
import { elements } from '../../domain/elements';
import { fraction } from '../../domain/reports/statistics';
import type { effects } from './inspection';

type StatProps = {
  name: string;
  value: number;
  base?: number;
  rate?: boolean;
  parts?: number[];
  detail?: string;
};

const sum = (values: number[]) => values.reduce((total, x) => total + x, 0);

export function Stat({ name, value, base, rate, parts = [], detail }: StatProps) {
  // Compare displayed hundredths so rounded terms never imply a false equality.
  const units = (v: number) => Math.sign(v) * Math.round(Math.abs(v) * (rate ? 10000 : 100));
  const show = (v: number) => format(v / 100, 2) + (rate ? '%' : '');
  const start = units(base ?? value);
  const delta = value - (base ?? value);
  const change = units(delta);
  const total = units(value);
  // Some passive modifiers only appear in the final observation.
  const terms = [...parts, delta - sum(parts)].map(units).filter(Boolean);
  const equation = terms.length
    ? show(start) +
      terms.map((v) => (v < 0 ? ' − ' : ' + ') + show(Math.abs(v))).join('') +
      (start + sum(terms) === total ? ' = ' : ' ≈ ') +
      show(total)
    : name + ' · ' + show(total);
  return (
    <div
      className={base !== undefined ? 'hint' : undefined}
      tabIndex={base !== undefined ? 0 : undefined}
    >
      <span>{name}</span>
      <b>
        {show(start)}
        {change !== 0 && (
          <small className={change > 0 ? 'gain' : 'loss'}>
            {' '}
            {change > 0 ? '+' : ''}
            {show(change)}
          </small>
        )}
      </b>
      {base !== undefined && <Tooltip label={equation}>{detail}</Tooltip>}
    </div>
  );
}

type CombatStatsProps = {
  actor: Actor;
  live: CombatInspection;
  parts: ReturnType<typeof effects>['parts'];
};

function damageBonus({ actor, live, parts }: CombatStatsProps): StatProps {
  const stats = actor.static_stats;
  const general = fraction(live.damage_bonus);
  const base = stats.damage_bonus ? fraction(stats.damage_bonus) : 0;
  const universal = parts('damage_bonus');
  const label = CATALOG.characters.find((c) => c.id === actor.character_id)?.element;
  const id = elements.find(([, name]) => name === label)?.[0];
  if (!id) return { name: tr('DMG Bonus'), value: general, base, parts: universal };
  const specific = stats.elemental_bonuses?.[id];
  const initial = fraction(stats.elemental_bonus) + (specific ? fraction(specific) : 0);
  // The short alias can coexist with the qualified modifier. Count the latter once.
  const bonuses = parts('damage_bonus:ECharacterElementType::CHARACTER_ELEMENT_TYPE_' + id);
  if (live.weapon_element_bonus !== undefined) bonuses.push(fraction(live.weapon_element_bonus));
  const elemental = initial + sum(bonuses);
  return {
    name: tr('Full DMG Bonus'),
    value: general + elemental,
    base: base + initial,
    parts: [...universal, ...bonuses],
    detail: tr(
      'Universal {0}% + {1} {2}%. Excludes hit-specific bonuses.',
      format(general * 100, 2),
      tr(label!),
      format(elemental * 100, 2),
    ),
  };
}

export function CombatStats(props: CombatStatsProps) {
  const { actor, live, parts } = props;
  const base = actor.static_stats;
  // The build summary rounds DEF to a whole point. Replay retains fractional DEF.
  const defense =
    base.base_def === undefined
      ? base.def
      : base.base_def * (1 + fraction(base.def_percent ?? '0/1')) +
        fraction(base.def_flat ?? '0/1');
  const charge = actor.gear_procs?.find((g) => g.kind === 'charge_efficiency');
  const baseEfficiency = charge ? fraction(charge.multiplier) : 1;
  return (
    <>
      <Stat
        name={tr('ATK')}
        value={fraction(live.atk)}
        base={fraction(base.atk)}
        parts={[...parts('atk_percent', base.base_atk), ...parts('atk_add')]}
      />
      {live.defense !== null && (
        <Stat
          name={tr('DEF')}
          value={fraction(live.defense)}
          base={defense}
          parts={[...parts('def_percent', base.base_def ?? 0), ...parts('def_add')]}
        />
      )}
      <Stat
        name={tr('CRIT Rate')}
        value={fraction(live.crit_rate)}
        base={fraction(base.crit_rate)}
        parts={parts('crit_rate_bonus')}
        rate
      />
      <Stat
        name={tr('CRIT DMG')}
        value={fraction(live.crit_damage_bonus)}
        base={fraction(base.crit_damage_bonus)}
        parts={parts('crit_damage_bonus')}
        rate
      />
      <Stat {...damageBonus(props)} rate />
      <Stat
        name={tr('Charge efficiency')}
        value={
          live.charge_efficiency === undefined ? baseEfficiency : fraction(live.charge_efficiency)
        }
        base={baseEfficiency}
        rate
      />
    </>
  );
}
