import type { ActiveBuffRef, BuffCatalogEntry, StateFrame } from '../contracts/timeline';
import type { ActorState, ScenarioReport } from '../contracts/report';
import type { ClockIndex } from './clocks';
import { sameObservation } from './identity';
import { assertTimelineInt, reconstructTargetStatuses } from './timeline-fold';

// Only absolute deadlines still pending at a World pause need projection.
export function projectIdleDeadlines(
  actors: ActorState[],
  targets: ScenarioReport['final_target_states'],
  stamina: StateFrame['stamina'] | null,
  clocks: ClockIndex,
  lastEventUs: number,
) {
  for (const [from, end] of clocks.intervals) {
    const start = Math.max(lastEventUs, from);
    if (end <= start) continue;
    const shift = (deadline: number) =>
      assertTimelineInt(deadline > start ? deadline + (end - start) : deadline, 'paused deadline');
    if (stamina) stamina.recovery_ready_at_us = shift(stamina.recovery_ready_at_us);
    for (const actor of actors) {
      for (const shield of actor.active_shields ?? []) {
        shield.expires_at_us = shift(shield.expires_at_us);
      }
    }
    for (const target of targets) {
      if (target.airborne_until_us !== undefined)
        target.airborne_until_us = shift(target.airborne_until_us);
      const state = target.break_state;
      if (state?.broken_until_us != null) state.broken_until_us = shift(state.broken_until_us);
    }
  }
}

export function assertIdleGapReconciliation(
  foldedActors: ActorState[],
  foldedTargets: ScenarioReport['final_target_states'],
  foldedBuffs: ActiveBuffRef[],
  catalog: BuffCatalogEntry[],
  finalTimeUs: number,
  hpMaxChanged: Set<number>,
  report: ScenarioReport,
) {
  for (let i = 0; i < foldedActors.length; i++) {
    const folded = foldedActors[i],
      final = report.final_actor_states[i];
    for (const key of [
      'slot',
      'character_id',
      'attack_mode',
      'energy',
      'energy_capacity',
      'energy_conserved',
      'initial_energy',
      'granted_energy',
      'spent_energy',
      'overflow_energy',
      'charge_remainder',
      'cycle',
      'resources',
    ] as const) {
      if (
        final.fractional_resources?.['hotori.timepiece'] &&
        ['energy', 'granted_energy', 'overflow_energy'].includes(key)
      )
        continue;
      if (!sameObservation(folded[key], final[key]))
        throw new Error('Folded timeline actor non-expiry state differs from final state.');
    }
    const { ['hotori.timepiece']: _f, ...foldedFrac } = folded.fractional_resources ?? {};
    const { ['hotori.timepiece']: _l, ...finalFrac } = final.fractional_resources ?? {};
    if (!sameObservation(foldedFrac, finalFrac))
      throw new Error('Folded timeline fractional resources differ from final state.');
    const survivingShields = (folded.active_shields ?? []).filter(
      (s) => s.expires_at_us > finalTimeUs,
    );
    if (!sameObservation(survivingShields, final.active_shields ?? []))
      throw new Error('Folded timeline shields differ from final actor state.');
    const ffStacks = foldedBuffs
      .filter((r) => {
        const def = catalog[r.buff_def_id];
        return (
          def.id === 'fireflies.crit_damage' &&
          def.source === 'set:fireflies' &&
          def.owner_actor === folded.slot &&
          def.recipient.type === 'specific_actor' &&
          def.recipient.target === folded.slot
        );
      })
      .map((r) => {
        if (r.duration.kind !== 'timed') throw new Error('Fireflies stacks must be timed.');
        const bonus = catalog[r.buff_def_id].stat_modifiers.crit_damage_bonus;
        if (!bonus) throw new Error('Fireflies stack lacks critical damage value.');
        return {
          stacks: r.stacks,
          expires_at_us: r.duration.expires_at_us,
          crit_damage_bonus: bonus,
        };
      });
    const ffTotal = ffStacks.reduce((sum, s) => sum + s.stacks, 0);
    const activeFf = ffStacks.map(({ expires_at_us, crit_damage_bonus }) => ({
      expires_at_us,
      crit_damage_bonus,
    }));
    if (
      ffTotal !== final.fireflies_stacks ||
      !sameObservation(activeFf, final.active_fireflies_stacks)
    )
      throw new Error('Folded timeline Fireflies stacks differ from final actor state.');
    if (hpMaxChanged.has(folded.slot)) {
      if (final.hp_max > folded.hp_max || final.hp > folded.hp || final.hp > final.hp_max)
        throw new Error('Folded timeline HP clamp after buff expiry does not reconcile.');
    } else if (folded.hp !== final.hp || folded.hp_max !== final.hp_max) {
      throw new Error('Folded timeline actor HP differs from final actor state.');
    }
  }
  for (let j = 0; j < foldedTargets.length; j++) {
    const candidate = structuredClone(foldedTargets[j]);
    const statuses = reconstructTargetStatuses(foldedBuffs, catalog, j);
    if (statuses.length > 0) candidate.statuses = statuses;
    else delete candidate.statuses;
    if (!sameObservation(candidate, report.final_target_states[j]))
      throw new Error('Folded timeline target state differs from final target state.');
  }
}
