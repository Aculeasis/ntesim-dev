import { tr } from '../../domain/locale';
import { useState } from 'react';

export function NumberInput({
  label,
  name,
  value,
  focus = false,
  hidden = false,
  max = 10,
  cap = false,
  onChange,
}: {
  label: string;
  name: string;
  value: number | string;
  onChange?: (text: string) => void;
  focus?: boolean;
  hidden?: boolean;
  max?: number;
  cap?: boolean;
}) {
  const [local, setLocal] = useState(String(value));
  if (hidden) return null;
  const text = onChange ? String(value) : local;
  const update = onChange ?? setLocal;
  const min = cap ? 20 : 1;
  const levels = !!onChange;
  const step = (amount: number) =>
    update(String(Math.max(min, Math.min(max, Number(text) + amount))));
  return (
    <div className="build-number">
      <label htmlFor={'build-' + name}>{label}</label>
      <div className={levels ? 'level-stepper' : undefined}>
        {levels && (
          <button
            type="button"
            aria-label={label + ' ' + tr('minus 10')}
            disabled={Number(text) <= min}
            onClick={() => step(-10)}
          >
            −
          </button>
        )}
        <input
          id={'build-' + name}
          name={name}
          type="number"
          step={cap ? 10 : 1}
          required
          min={min}
          max={max}
          value={text}
          onChange={(e) => update(e.target.valueAsNumber > max ? String(max) : e.target.value)}
          onKeyDown={(e) => {
            if (levels && (e.key === 'ArrowUp' || e.key === 'ArrowDown')) {
              e.preventDefault();
              step(e.key === 'ArrowUp' ? 10 : -10);
            }
          }}
          data-focus={focus}
        />
        {levels && (
          <button
            type="button"
            aria-label={label + ' ' + tr('plus 10')}
            disabled={Number(text) >= max}
            onClick={() => step(10)}
          >
            +
          </button>
        )}
      </div>
    </div>
  );
}

export function LevelFields({
  level,
  cap,
  onEdit,
  weapon = false,
  focus = false,
  hidden = false,
}: {
  level: number;
  cap: number;
  onEdit: () => void;
  weapon?: boolean;
  focus?: boolean;
  hidden?: boolean;
}) {
  const [current, setLevel] = useState(String(level));
  const [limit, setLimit] = useState(String(cap));
  if (hidden) return null;
  const validCap = (value: string) => Number(value) >= 20 && Number(value) % 10 === 0;
  return (
    <>
      <NumberInput
        name={weapon ? 'weaponLevel' : 'level'}
        label={weapon ? tr('Weapon level') : tr('Level')}
        value={current}
        max={validCap(limit) ? Number(limit) : 80}
        focus={focus}
        onChange={(next) => {
          setLevel(next);
          onEdit();
        }}
      />
      <NumberInput
        name={weapon ? 'weaponCap' : 'cap'}
        label={weapon ? tr('Weapon cap') : tr('Level cap')}
        value={limit}
        max={80}
        cap
        onChange={(next) => {
          setLimit(next);
          onEdit();
          if (validCap(next) && Number(current) > Number(next)) setLevel(next);
        }}
      />
    </>
  );
}
