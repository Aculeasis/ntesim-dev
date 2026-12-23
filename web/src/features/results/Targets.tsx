import { tr } from '../../domain/locale';
import { resistanceChannels } from '../../domain/elements';
import type { Target } from '../../domain/contracts/scenario';
import { fraction } from '../../domain/reports/statistics';
import { format, palette } from '../../components/ui/format';
import { Artwork } from '../../components/ui/Artwork';
import type { CSSProperties } from 'react';

export function Targets({ targets }: { targets: Target[] }) {
  return (
    <>
      {targets.map((t) => (
        <div
          className="target-card"
          key={t.target_index}
          style={{ '--target-color': palette[t.target_index % palette.length] } as CSSProperties}
        >
          <div className="target-header-line">
            <strong>
              {tr('Target') + ' '}
              {t.target_index + 1}:
            </strong>
            <div className="target-stats">
              <span>
                {tr('Lvl') + ' '}
                <b>{t.level ?? '—'}</b>
              </span>
              <span className="target-hp">
                {tr('HP') + ' '}
                <b>{format(t.hp_current)}</b> / {format(t.hp_max)}
              </span>
              <span>
                {tr('DEF') + ' '}
                <b>{format(t.defense)}</b>
              </span>
            </div>
          </div>
          <div
            className="target-resistances"
            role="group"
            aria-label={`${tr('Target RES')} ${t.target_index + 1}`}
          >
            {resistanceChannels.map(([key, name]) => {
              const overridden = t.elemental_resistances?.[key];
              const value = format(fraction(overridden ?? t.resistance) * 100, 2) + '%';
              return (
                <span
                  key={key}
                  className={
                    key === 'MENTAL' ? 'target-resistance mental-resistance' : 'target-resistance'
                  }
                  title={tr(
                    '{0} resistance: {1} ({2})',
                    tr(name),
                    value,
                    overridden === undefined
                      ? tr('base resistance')
                      : key === 'MENTAL'
                        ? 'mental%'
                        : tr('element override'),
                  )}
                >
                  <Artwork category="elements" id={name} alt={tr(name)} />
                  <span>{tr(name)}</span>
                  <b>{value}</b>
                </span>
              );
            })}
          </div>
        </div>
      ))}
    </>
  );
}
