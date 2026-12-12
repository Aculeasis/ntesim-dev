import type { ReplayEvent } from '../../domain/replay/events';
export type DamageInterval = { start: number; end: number; last: boolean };
export function inspectDamage(events: ReplayEvent[], horizon: number, interval: DamageInterval) {
  const { start, end, last } = interval;
  let best: ReplayEvent | undefined;
  for (const e of events) {
    if (!e.hit || e.time < start || e.time > end || (!last && e.time === end)) continue;
    if (!best?.hit || BigInt(e.hit.rounded_damage) > BigInt(best.hit.rounded_damage)) best = e;
  }
  if (best)
    return {
      time: best.time,
      limit: best.index + 1,
      message: 'Largest hit in this interval · ' + best.actor + ' · ' + best.action,
    };
  if (start > horizon)
    return { time: horizon, limit: Infinity, message: 'Trial ended before this interval.' };
  return { time: start, limit: Infinity, message: 'No hit in this interval for this seed.' };
}
