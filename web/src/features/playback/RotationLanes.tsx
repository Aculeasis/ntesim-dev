import { useLayoutEffect, useMemo, useRef, useState, type CSSProperties } from 'react';
import { english } from '../../domain/localization';
import type { ReplayEvent } from '../../domain/replay/events';
import { palette, format } from '../../components/ui/format';
import type { Playback } from './usePlayback';
import { markerLayout } from './markerLayout';

const markerLabels = {
  A: 'Normal attack',
  S: 'Skill',
  B: 'Ultimate',
  Q: 'QTE',
  '·': 'Other actions',
};
type Marker = keyof typeof markerLabels;

function actionMarker(event: ReplayEvent): Marker {
  if (event.inputRole === 'qte') return 'Q';
  if (event.primarySlot === 'normal') return 'A';
  if (event.primarySlot === 'skill') return 'S';
  if (event.primarySlot === 'ultimate') return 'B';
  return '·';
}

export function RotationLanes({ playback: p }: { playback: Playback }) {
  const { model: m, state, displayTime, displayHorizon } = p;
  const track = useRef<HTMLDivElement>(null);
  const [width, setWidth] = useState(0);
  const [hidden, setHidden] = useState<Marker[]>([]);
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
          .map(({ event, marker }) => ({ event, marker, time: displayTime(event.time) }));
        const layout = markerLayout(
          markers.map(({ time }) => time),
          displayHorizon,
          width,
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
    [m.request.actors, m.segments, actions, hidden, isFiltered, displayTime, displayHorizon, width],
  );
  const percent = (time: number) => `${(time / Math.max(1, displayHorizon)) * 100}%`;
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
    <div className="rotation-lanes" role="group" aria-label={`${p.timeLabel} rotation timeline`}>
      <div className="rotation-axis">
        <span />
        <div>
          {(displayHorizon > 0 ? [0, 0.25, 0.5, 0.75, 1] : [0]).map((f) => (
            <span key={f} style={{ left: `${f * 100}%` }}>
              {format((displayHorizon * f) / 1e6, 2)}s
            </span>
          ))}
        </div>
      </div>
      {m.request.actors.map((a, i) => {
        const { markers, layout, segments } = lanes[i];
        return (
          <div className="rotation-row" key={a.slot}>
            <span>{english.character(a.character_id)}</span>
            <div
              ref={i === 0 ? track : undefined}
              className="rotation-track"
              style={{ '--actor': palette[i % 4], height: layout.count * 31 } as CSSProperties}
            >
              {p.timeBasis === 'absolute' &&
                m.clocks.intervals.map(([start, end], index) => (
                  <span
                    key={`pause-${index}`}
                    className="timer-pause-segment"
                    style={{
                      left: percent(start),
                      width: percent(end - start),
                    }}
                    title={`Relative timer paused: absolute ${(start / 1e6).toFixed(3)}–${(end / 1e6).toFixed(3)}s`}
                  />
                ))}
              {segments.map(([start, end], i) => (
                <span
                  className="field-segment"
                  key={i}
                  style={{
                    left: percent(start),
                    width: percent(end - start),
                  }}
                  title={`On field ${(start / 1e6).toFixed(3)}–${(end / 1e6).toFixed(3)}s`}
                />
              ))}
              {markers.map(({ event: e, marker, time }, index) => (
                <button
                  className={`action-marker ${e.index === state.last?.index ? 'selected-event' : ''}`}
                  key={e.index}
                  data-event={e.index}
                  style={{
                    left: percent(time),
                    top: layout.rows[index] * 31 + 1,
                  }}
                  aria-label={`${e.actor} ${e.action} at ${format(time / 1e6, 3)} seconds`}
                  title={`${e.action} · ${(time / 1e6).toFixed(3)}s`}
                  onClick={() => p.seek(e.time, e.index + 1)}
                >
                  {marker}
                </button>
              ))}
              <i className="playhead" style={{ left: percent(displayTime(state.time)) }} />
            </div>
          </div>
        );
      })}
      {legend.length > 0 && (
        <div className="rotation-legend" role="group" aria-label="Timeline action types">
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
              {markerLabels[marker]}
            </label>
          ))}
        </div>
      )}
    </div>
  );
}
