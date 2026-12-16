import { useId, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { fixed, locale, plural, tr } from '../../domain/locale';
import type { SourceExecution } from '../../domain/contracts/source';
import type { ReplayEvent } from '../../domain/replay/events';
import { castDamage, castHits, type verifyDamageInspection } from '../../domain/replay/damage';
import type { Playback } from './usePlayback';
import { EventDetails } from './EventDetails';
import { damageFactors, type Factor } from './damageFactors';

export type DamageProps = {
  calculations?: ReturnType<typeof verifyDamageInspection>;
  calculationError: string;
  onCalculate?: () => Promise<void>;
};

type Selection = {
  execution: SourceExecution;
  playback: Playback;
  event: ReplayEvent;
  offsets: ReadonlyMap<ReplayEvent, number>;
};

function FactorList({ factors, event }: { factors: Factor[]; event: ReplayEvent }) {
  const [detail, setDetail] = useState<string | null>(tr('DMG Bonus'));
  const selected = factors.find((f) => f.label === detail && f.parts?.length);
  const hit = event.hit!;
  return (
    <>
      <div className="hit-factors">
        {factors.map(({ label, value, parts }) =>
          parts?.length ? (
            <button
              type="button"
              key={label}
              aria-expanded={label === detail}
              onClick={() => setDetail(label === detail ? null : label)}
            >
              <span>
                <span aria-hidden="true">{label === detail ? '▾ ' : '▸ '}</span>
                {label}
              </span>
              <b>{value}</b>
            </button>
          ) : (
            <div key={label}>
              <span>{label}</span>
              <b>{value}</b>
            </div>
          ),
        )}
        <div className="hit-result">
          <span>
            {tr('Hit damage')}
            {hit.critical && <small> {tr('CRIT')}</small>}
          </span>
          <b>{BigInt(hit.rounded_damage).toLocaleString(locale)}</b>
        </div>
      </div>
      {selected && (
        <div className="hit-parts">
          <strong>{selected.label}</strong>
          {selected.parts!.map(([label, value]) => (
            <span key={label}>
              {label} <b>{value}</b>
            </span>
          ))}
        </div>
      )}
    </>
  );
}

function HitStrip({
  hits,
  total,
  event,
  playback,
  offsets,
}: Omit<Selection, 'execution'> & {
  hits: ReplayEvent[];
  total: string;
}) {
  const strip = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const list = strip.current;
    const active = list?.querySelector<HTMLButtonElement>('[aria-pressed=true]');
    if (!list || !active) return;
    if (
      active.offsetLeft < list.scrollLeft ||
      active.offsetLeft + active.offsetWidth > list.scrollLeft + list.clientWidth
    ) {
      list.scrollLeft = active.offsetLeft - (list.clientWidth - active.offsetWidth) / 2;
    }
  }, [event]);
  return (
    <div className="hit-strip">
      <span>{tr('Hit')}</span>
      <div className="hit-options" role="group" aria-label={tr('Hits in this action')} ref={strip}>
        {hits.map((entry, i) => {
          const hit = entry.hit!;
          const damage = BigInt(hit.rounded_damage).toLocaleString(locale);
          const label = tr(
            'Hit {0} · Target {1} · {2} damage',
            i + 1,
            hit.target_index + 1,
            damage,
          );
          return (
            <button
              type="button"
              key={entry.index}
              aria-pressed={entry === event}
              aria-label={label}
              disabled={!offsets.has(entry)}
              onClick={() => playback.seek(entry.time, entry.index + 1)}
            >
              <span>{i + 1}</span> {damage}
            </button>
          );
        })}
      </div>
      <span className="hit-total">{total}</span>
    </div>
  );
}

export function DamageDetails({
  execution,
  playback,
  event,
  offsets,
  calculations,
  calculationError,
  onCalculate,
}: Selection & DamageProps) {
  const [open, setOpen] = useState(false);
  const id = useId();
  const hit = event.hit!;
  const calculation = calculations?.get(hit);
  const hits = useMemo(
    () => (open ? castHits(playback.model.events, execution.report, event) : []),
    [open, playback.model.events, execution.report, event],
  );
  const total = open
    ? hits.length +
      ' ' +
      plural(hits.length, 'hit', 'hits') +
      ' · ' +
      tr('{0} total', castDamage(hits).toLocaleString(locale))
    : '';
  const factors =
    open && calculation !== undefined ? damageFactors(hit, execution.report, calculation) : [];
  const text = factors.length
    ? [
        tr('Hit {0}', hits.indexOf(event) + 1) + ' · ' + total,
        ...factors.flatMap((f) => [
          f.label + '  ' + f.value,
          ...(f.parts ?? []).map(([k, v]) => '  ' + k + '  ' + v),
        ]),
      ].join('\n')
    : undefined;
  return (
    <>
      <EventDetails
        key={event.index}
        execution={execution}
        event={event}
        timestamp={
          playback.timeLabel + ' ' + fixed(playback.displayTime(event.time) / 1e6, 3) + tr('s')
        }
        calculationText={text}
        calculationControl={
          <button
            type="button"
            className="calculation-toggle"
            aria-expanded={open}
            aria-controls={open ? id : undefined}
            disabled={!open && !calculations && !onCalculate && !calculationError}
            onClick={() => {
              if (!open && !calculations) void onCalculate?.();
              setOpen(!open);
            }}
          >
            <span aria-hidden="true">{open ? '▴ ' : '▾ '}</span>
            {tr('Calculation')}
          </button>
        }
      />
      {open && (
        <section id={id} className="hit-calculation" aria-label={tr('Damage calculation')}>
          <HitStrip hits={hits} total={total} event={event} playback={playback} offsets={offsets} />
          {factors.length ? (
            <FactorList factors={factors} event={event} />
          ) : (
            <div role="status">
              {calculationError ||
                (calculation === null
                  ? tr('This hit uses a separate damage rule. Direct multipliers are unavailable.')
                  : tr('Loading calculation…'))}
            </div>
          )}
        </section>
      )}
    </>
  );
}
