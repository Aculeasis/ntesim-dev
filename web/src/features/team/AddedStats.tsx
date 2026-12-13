import type { CSSProperties } from 'react';
import { elementColors } from '../../components/ui/format';
import { Icon } from '../../components/ui/Artwork';
import type { ActorInspection } from '../../domain/contracts/script';
import { elements } from '../../domain/elements';

type Additions = ActorInspection['additive_stats'];
type Field = [key: string, label: string, icon: string, percent?: boolean];

const fields: Field[] = [
  ['hp', 'HP', 'hp'],
  ['atk', 'ATK', 'atk'],
  ['def', 'DEF', 'def'],
  ['hp_percent', 'HP bonus', 'hp', true],
  ['atk_percent', 'ATK bonus', 'atk', true],
  ['def_percent', 'DEF bonus', 'def', true],
  ['crit_rate', 'CRIT Rate', 'cr', true],
  ['crit_damage_bonus', 'CRIT DMG', 'cd', true],
  ['charge_efficiency', 'Charge', 'energy', true],
  ['damage_bonus', 'DMG', 'dmg', true],
  ['cycle_intensity', 'Cycle Int.', 'dmg'],
  ['break_intensity', 'Break Int.', 'dmg'],
  ['mental_damage_bonus', 'Mental DMG', 'dmg', true],
  ['healing_bonus', 'Healing', 'hp', true],
  ['shield_bonus', 'Shield', 'def', true],
  ...elements.map<Field>(([, name]) => [name.toLowerCase() + '_bonus', name, 'dmg', true]),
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
  for (const [key, label, , percent] of fields) {
    const text = String(data.get(key) ?? '')
      .trim()
      .replace(',', '.');
    if (!text) continue;
    if (text.length > 1000 || !/^(?:\d+\.?\d*|\.\d+|\d+\/[1-9]\d*)$/.test(text))
      throw new Error(`${label}${percent ? ' %' : ''} needs a nonnegative number or fraction.`);
    const [amount, divisor] = text.split('/');
    const [whole, fraction = ''] = amount.split('.');
    const n = BigInt(whole + fraction);
    const d = divisor ? BigInt(divisor) : 10n ** BigInt(fraction.length);
    const ratio = reduced(n, d * (percent ? 100n : 1n));
    if (ratio.some((part) => part > Number.MAX_SAFE_INTEGER))
      throw new Error(`${label} exceeds the supported precision.`);
    values[key] = ratio.join('/');
  }
  return values;
}

export function AddedStats({ values }: { values: Additions }) {
  return (
    <section className="added-stats" aria-label="Added stats">
      <header>
        <strong>Added stats</strong>
        <span>Leave blank to omit · 0 keeps the stat</span>
      </header>
      <div>
        {fields.map(([key, label, icon, percent]) => (
          <label
            key={key}
            title={key === 'damage_bonus' ? 'Universal DMG Bonus' : undefined}
            style={{ '--stat-color': elementColors[label] } as CSSProperties}
          >
            <Icon name={icon} />
            {label}
            <input
              name={key}
              aria-label={label + (percent ? ' %' : '')}
              inputMode="decimal"
              autoComplete="off"
              placeholder="—"
              defaultValue={display(values[key], percent)}
            />
            {percent && <span>%</span>}
          </label>
        ))}
      </div>
    </section>
  );
}
