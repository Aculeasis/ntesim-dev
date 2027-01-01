import { Fragment, useState } from 'react';
import { format } from '../../components/ui/format';
import { tr } from '../../domain/locale';
import { byExpiry, countdownSeconds, type ActiveEffect } from './inspection';

export function useEffectExpansion() {
  const [expanded, setExpanded] = useState(() => new Set<string>());
  function toggle(key: string) {
    setExpanded((previous) => {
      const next = new Set(previous);
      if (!next.delete(key)) next.add(key);
      return next;
    });
  }
  return { expanded, toggle };
}

export type EffectExpansion = ReturnType<typeof useEffectExpansion>;

function GroupBonuses({ effect, count }: { effect: ActiveEffect; count: number }) {
  if (!effect.terms?.length) return effect.bonuses;
  return (
    <>
      {effect.terms.map(({ name, value, unit }, index) => (
        <Fragment key={index}>
          {index > 0 && ' · '}
          {name} {format(value * count, 2)}
          {unit}{' '}
          <span className="effect-breakdown">
            ({count} × {format(value, 2)}
            {unit})
          </span>
        </Fragment>
      ))}
      {effect.condition && ' · ' + effect.condition}
    </>
  );
}

function EffectRow({ effect, compact = false }: { effect: ActiveEffect; compact?: boolean }) {
  const bonus = effect.targetBonus;
  if (bonus)
    return (
      <div className="state-effect-source">
        <div className="state-effect">
          <span>
            {effect.label}
            {effect.bonuses && <small>{effect.bonuses}</small>}
          </span>
          {effect.bonuses && <time>{countdownSeconds(effect.remainingUs)}</time>}
        </div>
        <div className="state-effect state-target-bonus">
          <span>
            <b>{bonus.benefit}</b> · {bonus.reason}
          </span>
          {bonus.remainingUs !== null && <time>{countdownSeconds(bonus.remainingUs)}</time>}
        </div>
      </div>
    );
  return (
    <div className="state-effect">
      <span>
        {effect.label}
        {!compact && effect.bonuses && <small>{effect.bonuses}</small>}
      </span>
      <time>{effect.durationLabel ?? countdownSeconds(effect.remainingUs)}</time>
    </div>
  );
}

export function ActiveEffects({
  active,
  expansion,
}: {
  active: ActiveEffect[];
  expansion: EffectExpansion;
}) {
  if (!active.length) return <span className="chart-note">{tr('No active effects')}</span>;

  const sorted = active.toSorted((a, b) => byExpiry(a.targetBonus ?? a, b.targetBonus ?? b));
  const groups = new Map<string, ActiveEffect[]>();
  for (const effect of sorted) {
    if (!effect.groupKey) continue;
    const group = groups.get(effect.groupKey);
    if (group) group.push(effect);
    else groups.set(effect.groupKey, [effect]);
  }

  // Keep pairs interleaved with other timers. Larger groups take their first row's place.
  return sorted.map((effect) => {
    const key = effect.groupKey;
    const group = key && groups.get(key);
    if (!key || !group || group.length < 3) return <EffectRow key={effect.id} effect={effect} />;
    if (group[0] !== effect) return null;
    const open = expansion.expanded.has(key);
    const showEarliest = !open && effect.remainingUs !== null;
    return (
      <div key={key} className="state-effect-group">
        <button
          type="button"
          className="state-effect"
          aria-expanded={open}
          onClick={() => expansion.toggle(key)}
        >
          <span aria-hidden="true">{open ? '▾' : '▸'}</span>
          <span>
            {effect.label}
            {!open && ' ×' + group.length}
            {effect.bonuses && (
              <small>
                {open ? effect.bonuses : <GroupBonuses effect={effect} count={group.length} />}
              </small>
            )}
          </span>
          <time title={showEarliest ? tr('Earliest expiration') : undefined}>
            {showEarliest && '*'}
            {effect.durationLabel ?? countdownSeconds(effect.remainingUs)}
          </time>
        </button>
        {open && group.slice(1).map((item) => <EffectRow key={item.id} effect={item} compact />)}
      </div>
    );
  });
}
