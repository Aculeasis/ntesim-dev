import { useMemo } from 'react';
import { Icon } from '../../components/ui/Artwork';
import type { TrialResult } from '../../domain/contracts/trials';
import type { Playback } from './usePlayback';
import { useReplayFlag } from './useReplayFlag';

export function ReplayPlayer({
  playback: p,
  samples,
  seed,
  onSeed,
  onLoad,
  disabled,
}: {
  playback: Playback;
  samples: TrialResult['samples'];
  seed: number;
  onSeed: (seed: number) => void;
  onLoad: () => void;
  disabled: boolean;
}) {
  const { model: m, state: s } = p;
  const [left, movePlayer] = useReplayFlag('player_left');
  const moveAction = left ? 'Move player to the right' : 'Move player to the left';
  const relative = p.timeBasis === 'relative';
  const switchTime = () => p.setTimeBasis(relative ? 'absolute' : 'relative');
  const timeAction = relative ? 'Switch to absolute time' : 'Switch to relative time';
  // Portable reports can carry seeds outside the Studio sample runner's range.
  const canLoad = Number.isSafeInteger(seed) && Number.isSafeInteger(m.request.seed);
  const seedOptions = useMemo(
    () =>
      samples.map(({ seed }) => (
        <option key={seed} value={seed}>
          {seed}
        </option>
      )),
    [samples],
  );
  return (
    <div className="replay-player" data-left={left} role="group" aria-label="Playback controls">
      <div className="replay-controls">
        <div className="replay-transport">
          <button
            data-replay="play"
            aria-label={p.playing ? 'Pause sample' : 'Play sample'}
            onClick={p.toggle}
          >
            {p.playing ? 'Ⅱ Pause' : '▶ Play'}
          </button>
          <button
            data-replay="reset"
            aria-label="Restart"
            title="Restart"
            onClick={() => p.seek(0)}
          >
            ↺
          </button>
          <button
            data-replay="previous"
            aria-label="Previous event"
            title="Previous event"
            onClick={() => p.step(-1)}
          >
            ←<span> Event</span>
          </button>
          <button
            data-replay="next"
            aria-label="Next event"
            title="Next event"
            onClick={() => p.step(1)}
          >
            <span>Event </span>→
          </button>
        </div>
        <select
          aria-label="Speed"
          data-replay="speed"
          value={p.speed}
          onChange={(e) => p.setSpeed(Number(e.target.value))}
        >
          {[0.25, 0.5, 1, 2, 4].map((v) => (
            <option value={v} key={v}>
              {v}×
            </option>
          ))}
        </select>
        <button
          className="replay-time"
          aria-label="Relative combat time"
          aria-describedby="replay-clock"
          aria-pressed={relative}
          title={timeAction}
          onClick={switchTime}
        >
          <strong className="replay-clock" id="replay-clock">
            <span>
              Absolute {(s.time / 1e6).toFixed(2)} / {(m.horizon / 1e6).toFixed(2)} s
            </span>
            <span>
              Relative {(m.clocks.relativeAt(s.time) / 1e6).toFixed(2)} /{' '}
              {(m.report.relative_elapsed_us / 1e6).toFixed(2)} s
            </span>
          </strong>
        </button>
        <div className="replay-sample">
          <label>
            {seed === m.report.seed ? 'Seed' : `Loaded ${m.report.seed} →`}
            <select
              id="sample-seed"
              aria-label="Seed"
              value={seed}
              disabled={disabled || !Number.isSafeInteger(m.request.seed)}
              onChange={(e) => onSeed(samples[e.target.selectedIndex].seed)}
            >
              {seedOptions}
            </select>
          </label>
          <button type="button" title={moveAction} aria-label={moveAction} onClick={movePlayer}>
            <Icon name={left ? 'moveRight' : 'moveLeft'} />
          </button>
          <button
            id="load-sample"
            aria-label="Load sample"
            disabled={disabled || !canLoad}
            title={canLoad ? undefined : 'This seed exceeds the Studio replay limit'}
            onClick={onLoad}
          >
            Load
          </button>
          <button
            className="player-clock-toggle"
            title={timeAction}
            aria-label={timeAction}
            aria-describedby="replay-clock"
            onClick={switchTime}
          >
            <Icon name="clock" />
          </button>
        </div>
        <input
          className="replay-seek"
          type="range"
          min="0"
          max={m.horizon}
          step="1"
          value={s.time}
          aria-label="Sample time"
          onChange={(e) => p.seek(Number(e.target.value))}
        />
      </div>
    </div>
  );
}
