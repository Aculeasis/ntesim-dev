import { useState } from 'react';
import { Dialog } from '../../components/ui/Dialog';
import type { Playback } from './usePlayback';
import { ReferenceLink } from '../../components/ui/ReferenceLink';

export function ReplayWindow({
  playback: p,
  from,
  to,
  change,
}: {
  playback: Playback;
  from: number;
  to: number;
  change: (start: number, length: number) => void;
}) {
  const [selecting, select] = useState(false);
  const [error, setError] = useState('');
  const span = to - from,
    limit = p.displayHorizon,
    now = p.displayTime(p.state.time);
  const zoom = (length: number) => {
    const center = now >= from && now <= to ? now : (from + to) / 2;
    change(center - length / 2, length);
  };
  const close = () => {
    select(false);
    setError('');
  };
  const seconds = (value: number) => Number((value / 1e6).toFixed(6));
  const label = (value: number) =>
    span < 1e6 ? seconds(value) : Number(seconds(value).toFixed(3));
  return (
    <div className="rotation-window" role="group" aria-label="Rotation window">
      <strong>Rotation · {p.timeLabel.toLowerCase()} time</strong>
      <div>
        <button
          aria-label="Previous interval"
          disabled={from === 0}
          onClick={() => change(from - span, span)}
        >
          ‹
        </button>
        <button aria-label="Select interval" onClick={() => select(true)} disabled={!limit}>
          {label(from)} – {label(to)} s
        </button>
        <button aria-label="Next interval" disabled={to >= limit} onClick={() => change(to, span)}>
          ›
        </button>
      </div>
      <div>
        <button aria-label="Zoom out" disabled={span >= limit} onClick={() => zoom(span * 2)}>
          −
        </button>
        <button aria-label="Zoom in" disabled={span <= 1000} onClick={() => zoom(span / 2)}>
          +
        </button>
        <button disabled={span >= limit} onClick={() => change(0, limit)}>
          Full
        </button>
      </div>
      <ReferenceLink section="combat-clocks">Clocks</ReferenceLink>
      {selecting && (
        <Dialog
          id="interval-dialog"
          title={'Select interval · ' + p.timeLabel.toLowerCase() + ' seconds'}
          onClose={close}
        >
          <form
            onSubmit={(e) => {
              e.preventDefault();
              const data = new FormData(e.currentTarget);
              const start = Math.round(Number(data.get('from')) * 1e6),
                end = Math.round(Number(data.get('to')) * 1e6);
              if (start >= end) {
                setError('End must be after start.');
                return;
              }
              change(start, end - start);
              close();
            }}
          >
            <label>
              From
              <input
                type="number"
                step="0.000001"
                min="0"
                max={seconds(limit)}
                name="from"
                required
                autoFocus
                defaultValue={seconds(from)}
              />
            </label>
            <label>
              To
              <input
                type="number"
                step="0.000001"
                min="0"
                max={seconds(limit)}
                name="to"
                required
                defaultValue={seconds(to)}
              />
            </label>
            {error && <p role="alert">{error}</p>}
            <button className="run-button">Show interval</button>
          </form>
        </Dialog>
      )}
    </div>
  );
}
