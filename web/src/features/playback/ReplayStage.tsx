import { plural, tr, locale } from '../../domain/locale';
import type { CSSProperties } from 'react';
import { CATALOG } from '../../domain/catalog';
import { display } from '../../domain/localization';
import { Artwork } from '../../components/ui/Artwork';
import { format, palette } from '../../components/ui/format';
import type { Playback } from './usePlayback';
export function ReplayStage({ playback: p }: { playback: Playback }) {
  const { model: m } = p;
  const cursor = p.state.snapshot;
  const s = m.inspectedState(cursor);
  const cutoff = s.time - 650000;
  const recentHits = m.events
    .slice(m.eventCountAt(cutoff, cursor.count), cursor.count)
    .filter((e) => e.hit && e.time > cutoff);
  return (
    <div id="combat-replay" data-playing={p.playing}>
      <div className="replay-arena">
        <div className="replay-actors">
          {s.actors.map((a, i) => {
            const { lastAction } = cursor.actors[a.slot],
              { cycle } = a,
              c = CATALOG.characters.find((c) => c.id === a.character_id),
              recent = recentHits.filter((e) => e.owner === a.slot),
              recentDamage = recent.reduce(
                (sum, event) => sum + BigInt(event.hit!.rounded_damage),
                0n,
              );
            return (
              <article
                className={`replay-actor ${a.slot === s.active ? 'on-field' : ''} ${recent.length ? 'hit-cue' : ''} ${lastAction && s.time - lastAction.time < 450000 ? 'cast-cue' : ''}`}
                key={a.slot}
                data-slot={a.slot}
                style={{ '--actor': palette[i % 4] } as CSSProperties}
              >
                <div className="replay-portrait">
                  <Artwork
                    category="characters"
                    id={c?.slug}
                    alt={display.character(a.character_id)}
                  />
                  <span className="on-field-label" hidden={a.slot !== s.active}>
                    {tr('ON FIELD')}
                  </span>
                  <span className="replay-hit" aria-hidden="true">
                    {recent.length
                      ? `${recent.some((e) => e.hit!.critical) ? tr('CRIT') + ' ' : ''}${recentDamage.toLocaleString(locale)}`
                      : ''}
                  </span>
                </div>
                <div className="replay-actor-body">
                  <strong>{display.character(a.character_id)}</strong>
                  <span className="replay-action">{lastAction?.action ?? tr('Ready')}</span>
                  <div className="energy-heading">
                    <span>{tr('Energy')}</span>
                    <b className="replay-energy-value">
                      {a.energy} / {a.capacity}
                    </b>
                  </div>
                  <div className="energy-track">
                    <i style={{ width: `${a.capacity ? (a.energy / a.capacity) * 100 : 0}%` }} />
                  </div>
                  <div className="replay-cycle">
                    <span>{tr('Cycle')}</span>
                    <div
                      className="energy-track"
                      role={cycle ? 'meter' : undefined}
                      aria-label={cycle ? tr('Cycle') : undefined}
                      aria-valuemin={cycle ? 0 : undefined}
                      aria-valuemax={cycle?.capacity}
                      aria-valuenow={cycle?.current}
                    >
                      <i
                        style={{
                          transform: `scaleX(${cycle ? cycle.current / cycle.capacity : 0})`,
                        }}
                      />
                    </div>
                    <b>{cycle ? `${cycle.current} / ${cycle.capacity}` : '—'}</b>
                  </div>
                  <span className="replay-actor-damage">
                    {format(a.damage, 2)}
                    {' ' + tr('damage ·') + ' '}
                    {a.hits}
                    {' ' + plural(a.hits, 'hit', 'hits')}
                  </span>
                </div>
              </article>
            );
          })}
        </div>
        <div className="replay-targets">
          {s.targets.map((t) => (
            <div className="replay-target" key={t.index} data-target={t.index}>
              <span className="target-symbol">◎</span>
              <strong>
                {tr('Target') + ' '}
                {t.index + 1}
              </strong>
              <span className="target-hp">
                {tr('HP') + ' '}
                {format(t.hp)} / {format(t.max)}
              </span>
              <span className="target-damage">
                {format(t.damage, 2)}
                {' ' + tr('damage')}
              </span>
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}
