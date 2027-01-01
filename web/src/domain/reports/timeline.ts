import type { EffectObservation, StateFrame } from '../contracts/timeline';
import type { ScenarioReport } from '../contracts/report';
import { assertIdleGapReconciliation, projectIdleDeadlines } from './timeline-idle';
import { sameObservation } from './identity';
import type { ClockIndex } from './clocks';
import { exactFraction, validateNonnegativeObservation as finite } from './validation-support';
import {
  actorDeltaHasChanges,
  actorSummaryFromDelta,
  advanceBuffsTo,
  applyActorDelta,
  applyBuffDiff,
  assertTimelineInt,
  validateBalance,
  validateBuffCatalog,
  validateBuffRef,
  validateEffectLinks,
  validateInspectionCounters,
  validateInspectionEffects,
  validateTargetStats,
  validateUniqueBuffs,
} from './timeline-fold';

// Include automatic returns and switches that do not hand off control.
function fieldSegments(report: ScenarioReport, clocks: ClockIndex) {
  const segments: { slot: number; start: number; end: number }[] = [];
  const totals = report.final_actor_states.map(() => ({ absolute: 0, relative: 0 }));
  let slot = report.state_timeline[0].active_actor_index,
    start = 0;
  for (const frame of report.state_timeline) {
    if (frame.active_actor_index === slot && frame.boundary.kind !== 'final') continue;
    const end = frame.time_us;
    if (end > start) {
      segments.push({ slot, start, end });
      totals[slot].absolute += end - start;
      totals[slot].relative += clocks.relativeAt(end) - clocks.relativeAt(start);
    }
    slot = frame.active_actor_index;
    start = end;
  }
  if (!sameObservation(totals, report.field_times))
    throw new Error('Field durations differ from the state timeline.');
  return segments;
}

export function validateStateTimeline(
  initialActor: number,
  report: ScenarioReport,
  clocks: ClockIndex,
) {
  const frames: StateFrame[] = report.state_timeline;
  if (!Array.isArray(frames) || frames.length < 2)
    throw new Error('State timeline requires initial and final boundary frames.');
  const nActors = report.final_actor_states.length,
    nTargets = report.final_target_states.length;
  const catalog = validateBuffCatalog(report, nActors, nTargets);
  const first = frames[0],
    last = frames[frames.length - 1];
  if (!Array.isArray(first.timers) || !Array.isArray(last.timers))
    throw new Error('Initial and final frames require native timer snapshots.');
  if (!Array.isArray(first.buffs) || !Array.isArray(report.final_buff_state.instances))
    throw new Error('Initial and final buff snapshots are required.');
  const initialActors = (first.actors ?? []).map(actorSummaryFromDelta);
  if (
    first.boundary.kind !== 'initial' ||
    first.time_us !== 0 ||
    first.active_actor_index !== initialActor ||
    first.buff_diff ||
    last.boundary.kind !== 'final' ||
    last.time_us !== report.absolute_elapsed_us ||
    last.time_us !== report.final_buff_state.time_us ||
    last.buffs != null ||
    last.buff_diff ||
    initialActors.length !== nActors ||
    initialActors.some((a, i) => a.slot !== i) ||
    (first.targets ?? []).length !== nTargets ||
    (first.targets ?? []).some((t, j) => t.target_index !== j) ||
    (last.actors?.length ?? 0) !== 0 ||
    (last.targets?.length ?? 0) !== 0 ||
    last.active_actor_index !== report.final_buff_state.active_actor_index ||
    last.active_actor_index !== frames[frames.length - 2].active_actor_index ||
    last.hits_end !== report.hit_receipts.length ||
    last.healing_end !== report.healing_receipts.length ||
    last.trace_end !== report.trace.length
  )
    throw new Error('State timeline does not reconcile native boundary states or receipts.');
  const stamina = report.combat_stamina;
  if (
    Boolean(first.stamina) !== Boolean(stamina) ||
    Boolean(last.stamina) !== Boolean(stamina) ||
    last.stamina?.current !== stamina?.current ||
    last.stamina?.spent !== stamina?.total_spent ||
    last.stamina?.recovered !== stamina?.total_recovered ||
    last.stamina?.recovery_ready_at_us !== stamina?.recovery_ready_at_us
  )
    throw new Error('State timeline stamina differs from the combat report.');
  if (
    first.initial_cycle !== undefined &&
    (!Array.isArray(first.initial_cycle) ||
      first.initial_cycle.length !== nActors ||
      initialActors.some((actor, slot) => {
        const pool = first.initial_cycle?.[slot];
        if (!pool) return true;
        const current = assertTimelineInt(pool.current, 'initial Cycle');
        const capacity = assertTimelineInt(pool.capacity, 'Cycle capacity', 1);
        return (
          current > capacity ||
          (actor.cycle && (actor.cycle.current !== current || actor.cycle.capacity !== capacity))
        );
      }))
  )
    throw new Error('State timeline contains invalid initial Cycle pools.');
  validateUniqueBuffs(first.buffs, catalog);
  validateUniqueBuffs(report.final_buff_state.instances, catalog);

  const foldedActors = initialActors,
    foldedTargets = structuredClone(first.targets ?? []);
  let foldedBuffs = structuredClone(first.buffs),
    foldedStamina = structuredClone(first.stamina ?? null);
  let lastNonFinalTimeUs = first.time_us,
    prevTime = 0,
    ordinal = 0,
    branchIndex = 0,
    ends = [0, 0, 0] as [number, number, number];
  const lastIdx = frames.length - 1;
  const links = new Map<number, EffectObservation[]>();

  for (let idx = 0; idx < frames.length; idx++) {
    const frame = frames[idx];
    for (const target of frame.targets ?? []) validateTargetStats(target);
    if (frame.stamina) {
      if (!report.combat_stamina) throw new Error('Timeline stamina has no profile.');
      validateBalance(frame.stamina.current, report.combat_stamina.profile.capacity, 'stamina');
    }
    const inspections = frame.inspection ?? [];
    if (!Array.isArray(inspections) || (idx === 0 && inspections.length !== nActors))
      throw new Error('Missing combat inspection data.');
    let lastSlot = -1;
    for (const entry of inspections) {
      if (!Number.isSafeInteger(entry.slot) || entry.slot <= lastSlot || entry.slot >= nActors)
        throw new Error('Invalid combat inspection slot.');
      lastSlot = entry.slot;
      for (const value of [entry.atk, entry.crit_rate, entry.crit_damage_bonus, entry.damage_bonus])
        exactFraction(value);
      if (entry.counters !== undefined) validateInspectionCounters(entry.counters);
      if (entry.effects !== undefined)
        validateInspectionEffects(entry.effects, nActors, report.final_target_states);
      const linked = entry.effects?.filter((e) => e.buff_instance_id !== null);
      if (linked?.length) links.set(entry.slot, linked);
      else links.delete(entry.slot);
      if (entry.weapon_element_bonus !== undefined) exactFraction(entry.weapon_element_bonus);
      if (entry.charge_efficiency !== undefined) exactFraction(entry.charge_efficiency);
      if (entry.defense !== null) exactFraction(entry.defense);
    }
    if (idx !== 0 && frame.initial_cycle !== undefined)
      throw new Error('Initial Cycle pools belong to the initial state frame.');
    if (frame.timers !== undefined && frame.timers !== null) {
      if (!Array.isArray(frame.timers)) throw new Error('Invalid native timer state.');
      let previous = -1;
      for (const timer of frame.timers) {
        const definition = report.timer_catalog![timer.timer_def_id];
        if (
          !Number.isSafeInteger(timer.timer_def_id) ||
          timer.timer_def_id <= previous ||
          !definition ||
          !Number.isSafeInteger(timer.expires_at_us) ||
          timer.expires_at_us <= clocks.elapsedAt(definition.clock_basis, frame.time_us)
        )
          throw new Error('Invalid native timer reference or remainder.');
        previous = timer.timer_def_id;
      }
    }
    finite(frame.time_us);
    if (
      frame.time_us < prevTime ||
      frame.time_us > report.absolute_elapsed_us ||
      frame.hits_end < ends[0] ||
      frame.hits_end > report.hit_receipts.length ||
      frame.healing_end < ends[1] ||
      frame.healing_end > report.healing_receipts.length ||
      frame.trace_end < ends[2] ||
      frame.trace_end > report.trace.length ||
      !Number.isSafeInteger(frame.active_actor_index) ||
      frame.active_actor_index < 0 ||
      frame.active_actor_index >= nActors
    )
      throw new Error('State timeline order, actor, or receipt prefix is invalid.');
    if (idx > 0 && idx < lastIdx) {
      if (frame.boundary.kind !== 'event')
        throw new Error('Intermediate state timeline frame must have event boundary.');
      if (
        !Number.isSafeInteger(frame.boundary.ordinal) ||
        frame.boundary.ordinal <= ordinal ||
        frame.boundary.ordinal > report.total_events_processed
      )
        throw new Error('State timeline event ordinal is invalid.');
      ordinal = frame.boundary.ordinal;
      if (frame.buffs !== undefined && frame.buffs !== null)
        throw new Error('Intermediate state timeline frame must use buff_diff instead of buffs.');
      const seenSlots = new Set<number>();
      for (const delta of frame.actors ?? []) {
        const slot = assertTimelineInt(delta.slot, 'actor delta slot');
        if (slot >= nActors || seenSlots.has(slot))
          throw new Error('Invalid or duplicate actor delta slot in timeline frame.');
        seenSlots.add(slot);
        if (!actorDeltaHasChanges(delta))
          throw new Error('Empty actor delta emitted in timeline frame.');
        foldedActors[slot] = applyActorDelta(foldedActors[slot], delta);
      }
      const seenTargets = new Set<number>();
      for (const target of frame.targets ?? []) {
        const tIdx = assertTimelineInt(target.target_index, 'target slot');
        if (tIdx >= nTargets || seenTargets.has(tIdx))
          throw new Error('Invalid or duplicate target delta slot in timeline frame.');
        seenTargets.add(tIdx);
        foldedTargets[tIdx] = structuredClone(target);
      }
      if (frame.buff_diff !== undefined && frame.buff_diff !== null) {
        const remove = frame.buff_diff.remove ?? [],
          upsert = frame.buff_diff.upsert ?? [];
        if (remove.length === 0 && upsert.length === 0)
          throw new Error('Empty buff_diff emitted in timeline frame.');
        const removeIds = new Set<number>();
        for (const id of remove) {
          if (removeIds.has(id)) throw new Error('Duplicate id in buff_diff.remove.');
          removeIds.add(id);
          if (!foldedBuffs.some((b) => b.instance_id === id))
            throw new Error('buff_diff.remove references inactive instance_id.');
        }
        const upsertIds = new Set<number>();
        for (const item of upsert) {
          const id = validateBuffRef(item, catalog);
          if (upsertIds.has(id)) throw new Error('Duplicate instance_id in buff_diff.upsert.');
          if (removeIds.has(id))
            throw new Error('buff_diff cannot both remove and upsert the same instance_id.');
          upsertIds.add(id);
          const existing = foldedBuffs.find((b) => b.instance_id === id);
          if (existing && sameObservation(existing, item))
            throw new Error('No-op buff_diff.upsert emitted.');
        }
        foldedBuffs = applyBuffDiff(foldedBuffs, frame.buff_diff);
      }
      if (frame.stamina !== undefined && frame.stamina !== null)
        foldedStamina = structuredClone(frame.stamina);
      lastNonFinalTimeUs = frame.time_us;
    }
    if (inspections.length || frame.buff_diff || idx === lastIdx) {
      const buffs = idx === lastIdx ? report.final_buff_state.instances : foldedBuffs;
      for (const [slot, effects] of links) validateEffectLinks(slot, effects, buffs, catalog);
    }
    for (let h = ends[0]; h < frame.hits_end; h++)
      if (report.hit_receipts[h].time_us !== frame.time_us)
        throw new Error('State timeline differs from hit time.');
    for (let h = ends[1]; h < frame.healing_end; h++) {
      const heal = report.healing_receipts[h];
      if (
        heal.time_us !== frame.time_us ||
        heal.source_actor_index < 0 ||
        heal.source_actor_index >= nActors ||
        heal.recipient_actor_index < 0 ||
        heal.recipient_actor_index >= nActors ||
        heal.applied + heal.excess !== heal.gross ||
        heal.hp_before + heal.applied !== heal.hp_after
      )
        throw new Error('State timeline healing settlement does not reconcile.');
    }
    if (report.live_branch_receipts?.length) {
      for (let i = ends[2]; i < frame.trace_end; i++) {
        const marker = report.trace[i];
        if (marker.event_kind !== 'live_branch') continue;
        const receipt = report.live_branch_receipts[branchIndex++];
        const { condition } = receipt;
        const value =
          condition.kind === 'target_hp_below'
            ? foldedTargets[condition.target_index]?.hp_current
            : foldedActors[frame.active_actor_index]?.energy;
        if (
          frame.boundary.kind !== 'event' ||
          marker.time_us !== frame.time_us ||
          marker.active_actor !== frame.active_actor_index ||
          marker.active_actor !== frames[idx - 1].active_actor_index ||
          value !== receipt.observed_value
        )
          throw new Error('Live branch observation differs from its state frame.');
      }
    }
    ends = [frame.hits_end, frame.healing_end, frame.trace_end];
    prevTime = frame.time_us;
  }

  const idleGap = last.time_us > lastNonFinalTimeUs;
  const hpMaxChanged = idleGap
    ? advanceBuffsTo(foldedBuffs, catalog, report.relative_elapsed_us)
    : new Set<number>();
  if (!sameObservation(foldedBuffs, report.final_buff_state.instances))
    throw new Error('Folded timeline buff_diff does not match final_buff_state.');
  if (!idleGap) {
    if (!sameObservation(foldedActors, report.final_actor_states))
      throw new Error('Folded timeline actor deltas do not match final_actor_states.');
    if (!sameObservation(foldedTargets, report.final_target_states))
      throw new Error('Folded timeline target states do not match final_target_states.');
    if (!sameObservation(foldedStamina, last.stamina ?? null))
      throw new Error('Folded timeline stamina does not match final frame.');
  } else {
    projectIdleDeadlines(foldedActors, foldedTargets, foldedStamina, clocks, lastNonFinalTimeUs);
    if (
      foldedStamina?.spent !== last.stamina?.spent ||
      foldedStamina?.recovery_ready_at_us !== last.stamina?.recovery_ready_at_us
    )
      throw new Error('Idle stamina spend or recovery deadline differs from final frame.');
    assertIdleGapReconciliation(
      foldedActors,
      foldedTargets,
      foldedBuffs,
      catalog,
      last.time_us,
      hpMaxChanged,
      report,
    );
  }
  return fieldSegments(report, clocks);
}
