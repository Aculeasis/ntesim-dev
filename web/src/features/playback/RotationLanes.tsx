import { plural, fixed, msg, tr } from '../../domain/locale';
import { useLayoutEffect, useMemo, useRef, useState, type CSSProperties } from 'react';
import { display } from '../../domain/localization';
import type { ReplayEvent } from '../../domain/replay/events';
import { palette, format } from '../../components/ui/format';
import type { Playback } from './usePlayback';
import { ReplayPanel } from './ReplayPanel';
import { Panel } from '../../components/ui/Panel';
import { ReplayWindow } from './ReplayWindow';
import { ChoicePopover } from '../../components/ui/ChoicePopover';
import { clipSpan, markerLayout } from './markerLayout';

const markerLabels = {
  A: msg('Normal attack'),
  S: msg('Skill'),
  B: msg('Ultimate'),
  Q: 'QTE',
  '·': msg('Other actions'),
};
type Marker = keyof typeof markerLabels;

export function actionMarker(event: ReplayEvent): Marker {
  if (event.inputRole === 'qte') return 'Q';
  if (event.primarySlot === 'normal') return 'A';
  if (event.primarySlot === 'skill') return 'S';
  if (event.primarySlot === 'ultimate') return 'B';
  return '·';
}

type RotationProps = {
  playback: Playback;
  compact: boolean;
  setCompact: (value: boolean) => void;
};

function useLaneOptions() {
  const [hidden, setHidden] = useState<Marker[]>([]);
  const [range, setRange] = useState({ start: 0, length: 30e6 });
  return { hidden, setHidden, range, setRange };
}

export function RotationLanes(props: RotationProps) {
  const options = useLaneOptions();
  return (
    <ReplayPanel id="rotation">
      <Panel>
        <LaneContents key={props.playback.timeBasis} {...props} {...options} />
      </Panel>
    </ReplayPanel>
  );
}

function LaneContents({
  playback: p,
  compact,
  setCompact,
  hidden,
  setHidden,
  range,
  setRange,
}: RotationProps & ReturnType<typeof useLaneOptions>) {
  const { model: m, state, displayTime, displayHorizon } = p;
  const track = useRef<HTMLDivElement>(null);
  const [width, setWidth] = useState(0);
  const [picked, pick] = useState<{
    events: ReplayEvent[];
    anchor: HTMLButtonElement;
    color: string;
  } | null>(null);
  useLayoutEffect(() => pick(null), [m.events]);
  const span = Math.min(displayHorizon, range.length);
  const from = Math.min(range.start, displayHorizon - span),
    to = from + span;
  const now = displayTime(state.time);
  function change(start: number, length: number) {
    const size = Math.min(displayHorizon, Math.round(length));
    const offset = Math.max(0, Math.min(displayHorizon - size, Math.round(start)));
    setRange({ start: offset, length: size });
    if (now < offset || now > offset + size) {
      // Find the first absolute instant in the selected display interval.
      let low = 0,
        high = m.horizon;
      while (low < high) {
        const mid = Math.floor(low + (high - low) / 2);
        if (displayTime(mid) < offset) low = mid + 1;
        else high = mid;
      }
      p.seek(low);
    }
  }
  useLayoutEffect(() => {
    if (now < from || now > to)
      setRange({
        start: Math.max(0, Math.min(displayHorizon - span, Math.floor(now - span / 5))),
        length: span,
      });
  }, [now, from, to, displayHorizon, span]);
  const actions = useMemo(
    () =>
      m.events.flatMap((event) => (event.admitted ? [{ event, marker: actionMarker(event) }] : [])),
    [m.events],
  );
  const legend = (Object.keys(markerLabels) as Marker[]).filter((marker) =>
    actions.some((action) => action.marker === marker),
  );
  const isFiltered = legend.some((marker) => hidden.includes(marker));
  const lanes = useMemo(
    () =>
      m.request.actors.map(({ slot }) => {
        const markers = actions
          .filter(({ event, marker }) => event.owner === slot && !hidden.includes(marker))
          .map(({ event, marker }) => ({ event, marker, time: displayTime(event.time) }))
          .filter(({ time }) => time >= from && time <= to);
        const layout = markerLayout(
          markers.map(({ time }) => time - from),
          span,
          width,
          compact,
        );
        const segments = m.segments
          .filter(
            (segment) =>
              segment.slot === slot &&
              (!isFiltered ||
                markers.some(
                  ({ event }) => event.time >= segment.start && event.time < segment.end,
                )),
          )
          .map(({ start, end }) => [displayTime(start), displayTime(end)] as const)
          .filter(([start, end]) => end > start);
        return { markers, layout, segments };
      }),
    [
      m.request.actors,
      m.segments,
      actions,
      hidden,
      isFiltered,
      displayTime,
      from,
      to,
      span,
      width,
      compact,
    ],
  );
  const percent = (time: number) => `${((time - from) / Math.max(1, span)) * 100}%`;
  useLayoutEffect(() => {
    const element = track.current;
    if (!element) return;
    const measure = () => setWidth(element.clientWidth);
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(element);
    return () => observer.disconnect();
  }, [m]);
  return (
    <div
      className="rotation-lanes"
      role="group"
      aria-label={tr('{0} rotation timeline', p.timeLabel)}
    >
      <ReplayWindow playback={p} from={from} to={to} change={change} />
      {legend.length > 0 && (
        <div className="rotation-legend" role="group" aria-label={tr('Timeline action types')}>
          <label className="compact-actions">
            <input
              type="checkbox"
              checked={compact}
              onChange={(e) => setCompact(e.target.checked)}
            />
            {tr('Group dense actions')}
          </label>
          {legend.map((marker) => (
            <label key={marker}>
              <input
                type="checkbox"
                checked={!hidden.includes(marker)}
                onChange={(event) => {
                  const checked = event.target.checked;
                  setHidden((current) =>
                    checked ? current.filter((value) => value !== marker) : [...current, marker],
                  );
                }}
              />
              <span aria-hidden="true">{marker}</span>
              {tr(markerLabels[marker])}
            </label>
          ))}
          {lanes.some((lane) => lane.layout.groups.some((group) => group.indices.length > 1)) && (
            <span className="group-help">{tr('Numbers open grouped actions')}</span>
          )}
        </div>
      )}
      <div className="rotation-axis">
        <span />
        <div>
          {(span > 0 ? (width < 400 ? [0, 0.5, 1] : [0, 0.25, 0.5, 0.75, 1]) : [0]).map((f) => (
            <span key={f} style={{ left: `${f * 100}%` }}>
              {format((from + span * f) / 1e6, span < 1e6 ? 6 : 2)}
              {tr('s')}
            </span>
          ))}
        </div>
      </div>
      {m.request.actors.map((a, i) => {
        const { markers, layout, segments } = lanes[i];
        return (
          <div className="rotation-row" key={a.slot}>
            <span>{display.character(a.character_id)}</span>
            <div
              ref={i === 0 ? track : undefined}
              className="rotation-track"
              style={{ '--actor': palette[i % 4], height: layout.count * 31 } as CSSProperties}
            >
              {p.timeBasis === 'absolute' &&
                m.clocks.intervals
                  .filter(([start, end]) => end > from && start < to)
                  .map(([start, end], index) => (
                    <span
                      key={`pause-${index}`}
                      className="timer-pause-segment"
                      style={clipSpan(start, end, from, to) ?? undefined}
                      title={tr(
                        'Relative timer paused: absolute {0}–{1}s',
                        fixed(start / 1e6, 3),
                        fixed(end / 1e6, 3),
                      )}
                    />
                  ))}
              {segments
                .filter(([start, end]) => end > from && start < to)
                .map(([start, end], i) => (
                  <span
                    className="field-segment"
                    key={i}
                    style={clipSpan(start, end, from, to) ?? undefined}
                    title={tr('On field {0}–{1}s', fixed(start / 1e6, 3), fixed(end / 1e6, 3))}
                  />
                ))}
              {layout.groups.map(({ first, row, indices }) => {
                const { event: e, marker, time } = markers[first];
                const group = indices.map((index) => markers[index].event);
                const multiple = group.length > 1;
                const label = multiple
                  ? group.length +
                    ' ' +
                    plural(group.length, 'action', 'actions') +
                    ' ·' +
                    ' ' +
                    e.actor +
                    ' · ' +
                    format(time / 1e6, 3) +
                    tr('s')
                  : e.actor + ' · ' + e.action + ' · ' + format(time / 1e6, 3) + tr('s');
                return (
                  <button
                    className={
                      'action-marker ' +
                      (group.some((x) => x.index === state.last?.index) ? 'selected-event' : '')
                    }
                    key={e.index}
                    data-event={e.index}
                    style={{ left: percent(time), top: row * 31 + 1 }}
                    aria-label={label}
                    title={label}
                    aria-haspopup={multiple ? 'dialog' : undefined}
                    aria-expanded={multiple ? picked?.events[0] === e : undefined}
                    onClick={(ev) => {
                      if (multiple) {
                        p.seek(state.time, state.count);
                        pick(
                          picked?.anchor === ev.currentTarget
                            ? null
                            : { events: group, anchor: ev.currentTarget, color: palette[i % 4] },
                        );
                      } else p.seek(e.time, e.index + 1);
                    }}
                  >
                    {multiple ? (group.length > 99 ? '99+' : group.length) : marker}
                  </button>
                );
              })}
              {now >= from && now <= to && (
                <i className="playhead" style={{ left: percent(now) }} />
              )}
            </div>
          </div>
        );
      })}
      {picked && (
        <ChoicePopover
          className="action-options"
          anchor={picked.anchor}
          label={tr('Grouped actions')}
          onClose={() => pick(null)}
        >
          <header>
            {picked.events[0].actor}
            {' ' + tr('· Absolute time')}
            <button
              type="button"
              aria-label={tr('Close grouped actions')}
              onClick={() => pick(null)}
            >
              ×
            </button>
          </header>
          {picked.events.map((e) => (
            <button
              key={e.index}
              data-event={e.index}
              style={{ '--actor': picked.color } as CSSProperties}
              onClick={() => {
                p.seek(e.time, e.index + 1);
                pick(null);
              }}
            >
              <b title={tr(markerLabels[actionMarker(e)])}>{actionMarker(e)}</b>
              <time>
                {fixed(e.time / 1e6, 6)}
                {tr('s')}
              </time>
              <span>{e.action}</span>
              <small>#{e.index + 1}</small>
            </button>
          ))}
        </ChoicePopover>
      )}
    </div>
  );
}
