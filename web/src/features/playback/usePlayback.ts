import { tr, locale } from '../../domain/locale';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import type { LiveProgramDeclarations, ScenarioRequest } from '../../domain/contracts/scenario';
import type { ScenarioReport } from '../../domain/contracts/report';
import { createReplay } from '../../domain/replay/model';
export function usePlayback(
  request: ScenarioRequest,
  report: ScenarioReport,
  visible: boolean,
  liveProgram?: LiveProgramDeclarations,
) {
  const model = useMemo(
    () => createReplay(request, report, liveProgram),
    [request, report, liveProgram, locale],
  );
  const [cursor, setCursor] = useState({ time: 0, limit: 0 }),
    [playing, setPlaying] = useState(false),
    [speed, setSpeed] = useState(1),
    [timeBasis, setTimeBasis] = useState<'absolute' | 'relative'>('absolute');
  const displayTime = useCallback(
    (time: number) => (timeBasis === 'relative' ? model.clocks.relativeAt(time) : time),
    [model.clocks, timeBasis],
  );
  const absoluteTime = useCallback(
    (time: number) => (timeBasis === 'relative' ? model.clocks.absoluteAt(time) : time),
    [model.clocks, timeBasis],
  );
  const timeRef = useRef(0);
  useEffect(() => {
    setPlaying(false);
    timeRef.current = 0;
    setCursor({ time: 0, limit: 0 });
  }, [request, report, liveProgram]);
  useEffect(() => {
    if (!visible) setPlaying(false);
  }, [visible]);
  useEffect(() => {
    const hide = () => {
      if (document.hidden) setPlaying(false);
    };
    document.addEventListener('visibilitychange', hide);
    return () => document.removeEventListener('visibilitychange', hide);
  }, []);
  useEffect(() => {
    if (!playing) return;
    let frame: number,
      position = displayTime(timeRef.current),
      last: number | null = null;
    const tick = (stamp: number) => {
      const delta = last === null ? 0 : stamp - last;
      last = stamp;
      position += delta * 1000 * speed;
      timeRef.current = Math.min(model.horizon, absoluteTime(position));
      setCursor({ time: timeRef.current, limit: Infinity });
      if (timeRef.current >= model.horizon) {
        setPlaying(false);
        return;
      }
      frame = requestAnimationFrame(tick);
    };
    frame = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(frame);
  }, [playing, speed, model, displayTime, absoluteTime]);
  const seek = (time: number, limit = time === 0 ? 0 : Infinity) => {
    setPlaying(false);
    timeRef.current = Math.max(0, Math.min(model.horizon, time));
    setCursor({ time: timeRef.current, limit });
  };
  const state = useMemo(() => model.cursorAt(cursor.time, cursor.limit), [model, cursor]);
  const step = (direction: number) => {
    const count = Math.max(0, Math.min(model.events.length, state.count + direction));
    seek(count ? model.events[count - 1].time : 0, count);
  };
  const toggle = () => {
    if (!playing && cursor.time >= model.horizon) {
      timeRef.current = 0;
      setCursor({ time: 0, limit: 0 });
    }
    setPlaying((v) => !v);
  };
  return {
    model,
    state,
    playing,
    speed,
    setSpeed,
    seek,
    seekDisplayTime: (time: number) => seek(absoluteTime(time)),
    step,
    toggle,
    timeBasis,
    setTimeBasis,
    displayTime,
    displayHorizon: displayTime(model.horizon),
    timeLabel: timeBasis === 'relative' ? tr('Relative') : tr('Absolute'),
  };
}
export type Playback = ReturnType<typeof usePlayback>;
