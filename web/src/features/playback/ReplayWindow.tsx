import { format } from '../../components/ui/format';
import { tr } from '../../domain/locale';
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
  const label = (value: number) => format(seconds(value), span < 1e6 ? 6 : 3);
  return (
    <div className="rotation-window" role="group" aria-label={tr('Rotation window')}>
      <strong>
        {tr('Rotation ·') + ' '}
        {p.timeLabel.toLowerCase()}
        {' ' + tr('time')}
      </strong>
      <div>
        <button
          aria-label={tr('Previous interval')}
          disabled={from === 0}
          onClick={() => change(from - span, span)}
        >
          ‹
        </button>
        <button aria-label={tr('Select interval')} onClick={() => select(true)} disabled={!limit}>
          {label(from)} – {label(to)}
          {' ' + tr('s')}
        </button>
        <button
          aria-label={tr('Next interval')}
          disabled={to >= limit}
          onClick={() => change(to, span)}
        >
          ›
        </button>
      </div>
      <div>
        <button aria-label={tr('Zoom out')} disabled={span >= limit} onClick={() => zoom(span * 2)}>
          −
        </button>
        <button aria-label={tr('Zoom in')} disabled={span <= 1000} onClick={() => zoom(span / 2)}>
          +
        </button>
        <button disabled={span >= limit} onClick={() => change(0, limit)}>
          {tr('Full')}
        </button>
      </div>
      <ReferenceLink section="combat-clocks">{tr('Clocks')}</ReferenceLink>
      {selecting && (
        <Dialog
          id="interval-dialog"
          title={tr('Select interval ·') + ' ' + p.timeLabel.toLowerCase() + ' ' + tr('seconds')}
          onClose={close}
        >
          <form
            onSubmit={(e) => {
              e.preventDefault();
              const data = new FormData(e.currentTarget);
              const start = Math.round(Number(data.get('from')) * 1e6),
                end = Math.round(Number(data.get('to')) * 1e6);
              if (start >= end) {
                setError(tr('End must be after start.'));
                return;
              }
              change(start, end - start);
              close();
            }}
          >
            <label>
              {tr('From')}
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
              {tr('To')}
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
            <button className="run-button">{tr('Show interval')}</button>
          </form>
        </Dialog>
      )}
    </div>
  );
}
