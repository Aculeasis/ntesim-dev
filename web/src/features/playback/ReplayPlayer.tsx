import { fixed, tr } from '../../domain/locale';
import { useMemo, useState } from 'react';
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
  const [collapsed, setCollapsed] = useState(false);
  const playerAction = collapsed ? tr('Expand player') : tr('Collapse player');
  const [left, movePlayer] = useReplayFlag('player_left');
  const moveAction = left ? tr('Move player to the right') : tr('Move player to the left');
  const relative = p.timeBasis === 'relative';
  const switchTime = () => p.setTimeBasis(relative ? 'absolute' : 'relative');
  const timeAction = relative ? tr('Switch to absolute time') : tr('Switch to relative time');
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
  // Keep React from revisiting every option on each playback frame.
  const seedLabel = tr('Seed');
  const seedDisabled = disabled || !Number.isSafeInteger(m.request.seed);
  const seedSelect = useMemo(
    () => (
      <select
        id="sample-seed"
        aria-label={seedLabel}
        value={seed}
        disabled={seedDisabled}
        onChange={(e) => onSeed(samples[e.target.selectedIndex].seed)}
      >
        {seedOptions}
      </select>
    ),
    [seedLabel, seed, seedDisabled, onSeed, samples, seedOptions],
  );
  return (
    <div
      className="replay-player"
      data-left={left}
      data-collapsed={collapsed}
      role="group"
      aria-label={tr('Playback controls')}
    >
      <div className="replay-controls">
        <div className="replay-transport">
          <button
            data-replay="play"
            aria-label={p.playing ? tr('Pause sample') : tr('Play sample')}
            onClick={p.toggle}
          >
            {p.playing ? tr('Ⅱ Pause') : tr('▶ Play')}
          </button>
          <button
            data-replay="reset"
            aria-label={tr('Restart')}
            title={tr('Restart')}
            onClick={() => p.seek(0)}
          >
            ↺
          </button>
          <button
            data-replay="previous"
            aria-label={tr('Previous event')}
            title={tr('Previous event')}
            onClick={() => p.step(-1)}
          >
            ←<span>{' ' + tr('Event')}</span>
          </button>
          <button
            data-replay="next"
            aria-label={tr('Next event')}
            title={tr('Next event')}
            onClick={() => p.step(1)}
          >
            <span>{tr('Event') + ' '}</span>→
          </button>
        </div>
        <select
          aria-label={tr('Speed')}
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
          type="button"
          className="player-size"
          aria-expanded={!collapsed}
          aria-label={playerAction}
          title={playerAction}
          onClick={() => setCollapsed(!collapsed)}
        >
          <Icon name={collapsed ? 'collapse' : 'expand'} />
        </button>
        <button
          className="replay-time"
          aria-label={tr('Relative combat time')}
          aria-describedby="replay-clock"
          aria-pressed={relative}
          title={timeAction}
          onClick={switchTime}
        >
          <strong className="replay-clock" id="replay-clock">
            <span>
              <span>{tr('Absolute')}</span> {fixed(s.time / 1e6, 2)} / {fixed(m.horizon / 1e6, 2)}
              {' ' + tr('s')}
            </span>
            <span>
              <span>{tr('Relative')}</span> {fixed(m.clocks.relativeAt(s.time) / 1e6, 2)} /{' '}
              {fixed(m.report.relative_elapsed_us / 1e6, 2)}
              {' ' + tr('s')}
            </span>
          </strong>
        </button>
        <div className="replay-sample">
          <label>
            {seed === m.report.seed ? seedLabel : tr('Loaded {0} →', m.report.seed)}
            {seedSelect}
          </label>
          <button type="button" title={moveAction} aria-label={moveAction} onClick={movePlayer}>
            <Icon name={left ? 'moveRight' : 'moveLeft'} />
          </button>
          <button
            id="load-sample"
            aria-label={tr('Load sample')}
            disabled={disabled || !canLoad}
            title={canLoad ? undefined : tr('This seed exceeds the Studio replay limit')}
            onClick={onLoad}
          >
            {tr('Load')}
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
          max={p.displayHorizon}
          step="1"
          value={p.displayTime(s.time)}
          aria-label={tr('Sample time')}
          onChange={(e) => p.seekDisplayTime(Number(e.target.value))}
        />
      </div>
    </div>
  );
}
