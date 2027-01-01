import { msg, tr } from '../../domain/locale';
import { useId, useState, type CSSProperties } from 'react';
import { elementColors } from '../../components/ui/format';
import { Icon } from '../../components/ui/Artwork';
import { Tooltip } from '../../components/ui/Tooltip';
import type { ActorInspection } from '../../domain/contracts/script';
import { elements, resistanceChannels } from '../../domain/elements';

type Additions = ActorInspection['additive_stats'];
type Field = [key: string, label: string, icon: string, percent?: boolean];

const fields: Field[] = [
  ['hp', msg('HP'), 'hp'],
  ['atk', msg('ATK'), 'atk'],
  ['def', msg('DEF'), 'def'],
  ['hp_percent', msg('HP bonus'), 'hp', true],
  ['atk_percent', msg('ATK bonus'), 'atk', true],
  ['def_percent', msg('DEF bonus'), 'def', true],
  ['crit_rate', msg('CRIT Rate'), 'cr', true],
  ['crit_damage_bonus', msg('CRIT DMG'), 'cd', true],
  ['charge_efficiency', msg('Charge'), 'energy', true],
  ['damage_bonus', msg('DMG'), 'dmg', true],
  ['cycle_intensity', msg('Cycle Int.'), 'dmg'],
  ['break_intensity', msg('Break Int.'), 'dmg'],
  ['mental_damage_bonus', msg('Mental DMG'), 'dmg', true],
  ['healing_bonus', msg('Healing'), 'hp', true],
  ['shield_bonus', msg('Shield'), 'def', true],
  ...elements.map<Field>(([, name]) => [name.toLowerCase() + '_bonus', name, 'dmg', true]),
];

const damageModifiers: Field[] = [
  ['attack_damage_bonus', msg('Attack DMG'), 'dmg', true],
  ['skill_damage_bonus', msg('Skill DMG'), 'dmg', true],
  ['burst_damage_bonus', msg('Burst DMG'), 'dmg', true],
  ['summon_damage_bonus', msg('Summon DMG'), 'dmg', true],
];

const penetrationModifiers: Field[] = [
  ['resistance_penetration', msg('All types'), 'dmg', true],
  ...resistanceChannels.map<Field>(([, name]) => [
    name.toLowerCase() + '_penetration',
    name,
    'dmg',
    true,
  ]),
];

function reduced(n: bigint, d: bigint) {
  let a = n,
    b = d;
  while (b) [a, b] = [b, a % b];
  return [n / a, d / a];
}

// Never round a repeating input just because a different field was edited.
function display(value: string | undefined, percent = false) {
  if (!value) return '';
  const [num, den] = value.split('/').map(BigInt);
  const [n, d] = reduced(num * (percent ? 100n : 1n), den);
  if (d === 1n) return String(n);
  let rest = n % d;
  let text = n / d + '.';
  // A terminating fraction with a safe integer denominator needs at most 52 places.
  for (let i = 0; rest && i < 53; i++) {
    rest *= 10n;
    text += rest / d;
    rest %= d;
  }
  return rest ? n + '/' + d : text;
}

export function readAdditions(data: FormData): Additions {
  const values: Additions = {};
  for (const [key, label, , percent] of [...fields, ...damageModifiers, ...penetrationModifiers]) {
    const text = String(data.get(key) ?? '')
      .trim()
      .replace(',', '.');
    if (!text) continue;
    if (text.length > 1000 || !/^(?:\d+\.?\d*|\.\d+|\d+\/[1-9]\d*)$/.test(text))
      throw new Error(
        tr('{0}{1} needs a nonnegative number or fraction.', tr(label), percent ? ' %' : ''),
      );
    const [amount, divisor] = text.split('/');
    const [whole, fraction = ''] = amount.split('.');
    const n = BigInt(whole + fraction);
    const d = divisor ? BigInt(divisor) : 10n ** BigInt(fraction.length);
    const ratio = reduced(n, d * (percent ? 100n : 1n));
    if (ratio.some((part) => part > Number.MAX_SAFE_INTEGER))
      throw new Error(tr('{0} exceeds the supported precision.', tr(label)));
    values[key] = ratio.join('/');
  }
  return values;
}

function AdditionFields({
  values,
  fields,
  suffix = '',
}: {
  values: Additions;
  fields: Field[];
  suffix?: string;
}) {
  return (
    <div className="added-stats-grid">
      {fields.map(([key, label, icon, percent]) => (
        <label
          key={key}
          title={key === 'damage_bonus' ? tr('Universal DMG Bonus') : undefined}
          style={{ '--stat-color': elementColors[label] } as CSSProperties}
        >
          <Icon name={icon} />
          {tr(label)}
          <input
            name={key}
            aria-label={tr(label) + suffix + (percent ? ' %' : '')}
            inputMode="decimal"
            autoComplete="off"
            placeholder="—"
            defaultValue={display(values[key], percent)}
          />
          {percent && <span>%</span>}
        </label>
      ))}
    </div>
  );
}

export function AddedStats({ values }: { values: Additions }) {
  const [view, setView] = useState<'stats' | 'modifiers'>('stats');
  return (
    <section className="added-stats" aria-label={tr('Added stats')}>
      <header>
        <strong>{tr('Added')}</strong>
        <div className="added-stats-tabs" role="group" aria-label={tr('Added stats view')}>
          <button type="button" aria-pressed={view === 'stats'} onClick={() => setView('stats')}>
            {tr('stats')}
          </button>
          <button
            type="button"
            aria-pressed={view === 'modifiers'}
            onClick={() => setView('modifiers')}
          >
            {tr('modifiers')}
          </button>
        </div>
      </header>
      <div className="added-stats-panels">
        <div inert={view !== 'stats'}>
          <AdditionFields values={values} fields={fields} />
        </div>
        <div inert={view !== 'modifiers'}>
          <AddedModifiers values={values} />
        </div>
      </div>
    </section>
  );
}

export function AddedModifiers({ values }: { values: Additions }) {
  const penetrationId = useId();
  return (
    <div className="modifier-fields">
      <section className="modifier-group" aria-label={tr('Damage bonuses')}>
        <AdditionFields values={values} fields={damageModifiers} />
      </section>
      <section className="modifier-group" aria-labelledby={penetrationId}>
        <div className="modifier-divider">
          <h3 id={penetrationId} className="hint" tabIndex={0}>
            {tr('Resistance penetration')}
            <Icon name="info" />
            <Tooltip label={tr('Resistance penetration')}>
              {tr(
                'This character ignores part of the target’s resistance. A value for a specific damage type overrides All types, even when set to zero.',
              )}
            </Tooltip>
          </h3>
        </div>
        <AdditionFields
          values={values}
          fields={penetrationModifiers}
          suffix={' ' + tr('penetration')}
        />
      </section>
    </div>
  );
}
