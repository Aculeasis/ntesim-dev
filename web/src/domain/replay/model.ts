import type { LiveProgramDeclarations, ScenarioRequest } from '../contracts/scenario';
import type { ScenarioReport } from '../contracts/report';
import { replayEvents, fieldSegments, type ReplayEvent } from './events';
import { validateObservations } from '../reports/validation';
import { actorSummaryFromDelta, applyActorDelta, applyBuffDiff } from '../reports/timeline-fold';
import { ClockIndex } from '../reports/clocks';

export function createReplay(
  request: ScenarioRequest,
  report: ScenarioReport,
  liveProgram?: LiveProgramDeclarations,
) {
  const admissions = validateObservations(
    request,
    report,
    liveProgram?.branches,
    liveProgram?.energy_waits,
  );
  const clocks = new ClockIndex(report);
  const initial = report.state_timeline[0];
  if (!initial || initial.boundary.kind !== 'initial')
    throw new Error('Missing recorded initial state.');
  const events = replayEvents(report, admissions),
    horizon = report.absolute_elapsed_us,
    segments = fieldSegments(request, events, horizon);
  const start = () => {
    const native = {
      time_us: initial.time_us,
      boundary: initial.boundary,
      frameIndex: 0,
      active_actor_index: initial.active_actor_index,
      inspection: [...(initial.inspection ?? [])],
      actors: (initial.actors ?? []).map(actorSummaryFromDelta),
      targets: [...(initial.targets ?? [])],
      buffs: [...(initial.buffs ?? [])],
      timers: [...(initial.timers ?? [])],
      ...(initial.stamina !== undefined ? { stamina: initial.stamina } : {}),
      hits_end: initial.hits_end,
      healing_end: initial.healing_end,
      trace_end: initial.trace_end,
    };
    return {
      native,
      count: 0,
      lastActions: new Map<number, ReplayEvent>(),
      damage: 0n,
      actorTotals: native.actors.map(() => ({ damage: 0n, hits: 0 })),
      targetTotals: native.targets.map(() => ({ damage: 0n, hits: 0 })),
    };
  };

  // Keep one folded prefix. Forward playback applies only new events. A rewind
  // starts from the recorded initial state, including equal-time step limits.
  let prefix: ReturnType<typeof start> | undefined;
  const snapshotAt = (time: number, count: number) => {
    if (prefix && count < prefix.count) prefix = undefined;
    const firstHit = prefix?.native.hits_end ?? 0;
    prefix ??= start();
    const { native, lastActions, actorTotals, targetTotals } = prefix;
    for (let i = prefix.count; i < count; i++) {
      const e = events[i];
      if (e.admitted && e.owner !== null) lastActions.set(e.owner, e);
      if (e.kind === 'state_boundary') {
        const frame = report.state_timeline[e.frameIndex];
        for (const entry of frame.inspection ?? []) native.inspection[entry.slot] = entry;
        if (frame.boundary.kind === 'final') {
          native.actors = [...report.final_actor_states];
          native.targets = [...report.final_target_states];
          native.buffs = [...report.final_buff_state.instances];
        } else {
          for (const actor of frame.actors ?? []) {
            native.actors[actor.slot] =
              frame.boundary.kind === 'event'
                ? applyActorDelta(native.actors[actor.slot], actor)
                : actorSummaryFromDelta(actor);
          }
          for (const target of frame.targets ?? []) native.targets[target.target_index] = target;
          if (frame.buffs) native.buffs = [...frame.buffs];
          else if (frame.buff_diff) native.buffs = applyBuffDiff(native.buffs, frame.buff_diff);
        }
        if (frame.stamina !== undefined && frame.stamina !== null) native.stamina = frame.stamina;
        if (frame.timers) native.timers = [...frame.timers];
        Object.assign(native, {
          time_us: frame.time_us,
          boundary: frame.boundary,
          frameIndex: e.frameIndex,
          active_actor_index: frame.active_actor_index,
          hits_end: frame.hits_end,
          healing_end: frame.healing_end,
          trace_end: frame.trace_end,
        });
      }
    }
    // Accumulate settled integers before the presentation conversion.
    for (let i = firstHit; i < native.hits_end; i++) {
      const hit = report.hit_receipts[i];
      const value = BigInt(hit.rounded_damage);
      prefix.damage += value;
      const actor = actorTotals[hit.actor_index],
        target = targetTotals[hit.target_index];
      actor.damage += value;
      actor.hits++;
      target.damage += value;
      target.hits++;
    }
    prefix.count = count;
    const actors = native.actors.map((a) => ({
      slot: a.slot,
      character_id: a.character_id,
      energy: a.energy,
      capacity: a.energy_capacity,
      cycle: a.cycle ?? initial.initial_cycle?.[a.slot],
      damage: Number(actorTotals[a.slot].damage),
      hits: actorTotals[a.slot].hits,
      spent: a.spent_energy,
      granted: a.granted_energy,
      overflow: a.overflow_energy,
      charge_remainder: a.charge_remainder ?? '0/1',
      lastAction: lastActions.get(a.slot) ?? null,
    }));
    const targets = native.targets.map((a) => ({
      index: a.target_index,
      hp: a.hp_current,
      max: a.hp_max,
      damage: Number(targetTotals[a.target_index].damage),
      hits: targetTotals[a.target_index].hits,
    }));
    return {
      time,
      active: native.active_actor_index,
      actors,
      targets,
      damage: Number(prefix.damage),
      hits: native.hits_end,
      last: events[count - 1] ?? null,
      count,
      // Slot arrays change in place. Keep previously returned snapshots stable.
      native: {
        ...native,
        actors: [...native.actors],
        targets: [...native.targets],
        inspection: [...native.inspection],
      },
    };
  };
  // A cursor includes an ordered prefix, even if a receipt in a frame is
  // timestamped earlier than a preceding trace. Index the prefix's latest time.
  const prefixTimes = new Float64Array(events.length);
  for (let i = 0; i < events.length; i++)
    prefixTimes[i] = Math.max(prefixTimes[i - 1] ?? 0, events[i].time);

  function eventCountAt(time: number, limit = Infinity) {
    let count = 0,
      end = Math.min(events.length, limit);
    while (count < end) {
      const mid = (count + end) >>> 1;
      if (prefixTimes[mid] <= time) count = mid + 1;
      else end = mid;
    }
    return count;
  }

  function cursorAt(time: number, limit = Infinity) {
    const t = Math.max(0, Math.min(horizon, Number(time) || 0));
    const count = eventCountAt(t, limit);
    // Only the stage and state panel need the folded frame. Share it on first access.
    let snapshot: ReturnType<typeof snapshotAt> | undefined;
    return {
      time: t,
      count,
      last: events[count - 1] ?? null,
      get snapshot() {
        return (snapshot ??= snapshotAt(t, count));
      },
    };
  }
  const stateAt = (time: number, limit = Infinity) => cursorAt(time, limit).snapshot;
  // Events in a frame share a committed state, even at equal timestamps.
  // Keep the stage cursor on the exact step the user chose.
  const boundaries = events.filter((e) => e.kind === 'state_boundary');
  function inspectedState(state: ReturnType<typeof stateAt>) {
    const frame = state.last?.frameIndex;
    if (!frame || state.native.frameIndex === frame) return state;
    const boundary = boundaries[frame - 1];
    // An expiry in an idle gap can be recorded by the next, later settlement.
    // Keep its timestamp without revealing the outcome of that future event.
    if (boundary.time > state.time) return state;
    return stateAt(boundary.time, boundary.index + 1);
  }
  return {
    request,
    report,
    clocks,
    horizon,
    events,
    segments,
    eventCountAt,
    cursorAt,
    stateAt,
    inspectedState,
  };
}
export type ReplayModel = ReturnType<typeof createReplay>;
