import { tr, locale } from '../../domain/locale';
import { useState } from 'react';
import { Artwork } from '../../components/ui/Artwork';
import { ChoicePopover } from '../../components/ui/ChoicePopover';
import type { WeaponChoices } from '../../domain/contracts/script';
import { errorMessage } from '../../components/ui/format';
import { CATALOG } from '../../domain/catalog';

export function GearPicker({
  kind,
  value,
  onChange,
  weaponChoices,
  focus,
}: {
  kind: 'weapons' | 'sets';
  value: string;
  onChange: (id: string) => void;
  weaponChoices?: () => WeaponChoices;
  focus: boolean;
}) {
  const [anchor, open] = useState<HTMLButtonElement | null>(null);
  const weapon = kind === 'weapons';
  const [available, setAvailable] = useState<WeaponChoices>();
  const [error, setError] = useState('');
  const label = weapon ? tr('Weapon') : tr('Cartridge set');
  const names = CATALOG[kind];
  const choices = Object.keys(names).sort((a, b) => names[a].localeCompare(names[b], locale));
  function show(button: HTMLButtonElement) {
    if (weaponChoices && !available) {
      try {
        setAvailable(weaponChoices());
        setError('');
      } catch (e) {
        setError(tr('Could not load weapon choices. {0}', errorMessage(e)));
        return;
      }
    }
    open(button);
  }
  function content(id: string) {
    if (!id) return <span>{tr('Unequipped')}</span>;
    return (
      <>
        <Artwork category={weapon ? 'weapons' : 'cartridges'} id={id} alt="" />
        <span>{names[id]}</span>
      </>
    );
  }
  function option(id: string) {
    return (
      <button
        type="button"
        key={id}
        data-id={id}
        aria-pressed={value === id}
        onClick={() => {
          onChange(id);
          open(null);
        }}
      >
        {content(id)}
      </button>
    );
  }
  return (
    <div className="gear-field">
      <span>{label}</span>
      <button
        type="button"
        className="gear-select"
        aria-label={label + ': ' + (names[value] ?? tr('Unequipped'))}
        title={names[value]}
        data-focus={focus}
        aria-haspopup="dialog"
        aria-expanded={!!anchor}
        onClick={(e) => (anchor ? open(null) : show(e.currentTarget))}
        onKeyDown={(e) => {
          if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
            e.preventDefault();
            show(e.currentTarget);
          }
        }}
      >
        {content(value)}
        <span aria-hidden="true">▾</span>
      </button>
      {error && <span role="alert">{error}</span>}
      {anchor && (
        <ChoicePopover
          className="gear-options"
          anchor={anchor}
          label={label}
          onClose={() => open(null)}
        >
          {option('')}
          {weapon
            ? ['S', 'A', 'B'].map((rank) => {
                const entries = choices.filter((id) => available?.ranks[id] === rank);
                return (
                  entries.length > 0 && (
                    <div key={rank} role="group" aria-label={tr('{0} rank', rank)} data-rank={rank}>
                      <strong>{rank}</strong>
                      {entries.map(option)}
                    </div>
                  )
                );
              })
            : choices.map(option)}
        </ChoicePopover>
      )}
    </div>
  );
}
