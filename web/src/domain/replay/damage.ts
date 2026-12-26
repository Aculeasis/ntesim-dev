import type { DamageCalculation, DamageInspection, HitReceipt } from '../contracts/hit';
import type { ScenarioReport } from '../contracts/report';
import { tr } from '../locale';
import type { ReplayEvent } from './events';

export function verifyDamageInspection(report: ScenarioReport, inspection: DamageInspection) {
  const calculations = new Map<HitReceipt, DamageCalculation | null>();
  if (
    !report.execution_completed ||
    !report.invariants_passed ||
    inspection.seed !== report.seed ||
    inspection.engine_source_sha256 !== report.engine_source_sha256 ||
    inspection.combat_setup_sha256 !== report.combat_setup_sha256 ||
    inspection.relative_elapsed_us !== report.relative_elapsed_us ||
    inspection.absolute_elapsed_us !== report.absolute_elapsed_us ||
    inspection.total_damage_exact !== report.total_damage_exact ||
    inspection.hits.length !== report.hit_receipts.length
  )
    throw new Error(tr('Damage calculation differs from the loaded sample.'));
  for (const [i, hit] of report.hit_receipts.entries()) {
    const row = inspection.hits[i];
    if (
      row.time_us !== hit.time_us ||
      row.actor_index !== hit.actor_index ||
      row.target_index !== hit.target_index ||
      row.metadata_id !== hit.metadata_id ||
      row.command_index !== (hit.command_index ?? null) ||
      row.autonomous_event_index !== (hit.autonomous_event_index ?? null) ||
      row.critical !== hit.critical ||
      row.damage !== hit.damage ||
      BigInt(row.rounded_damage) !== BigInt(hit.rounded_damage)
    )
      throw new Error(tr('Damage calculation differs from the selected hit.'));
    calculations.set(hit, row.calculation);
  }
  return calculations;
}

// A cast can land on several targets in one frame. Preserve the receipt order,
// including entries hidden by the current log filters, for numbering and totals.
export function castHits(events: ReplayEvent[], report: ScenarioReport, selected: ReplayEvent) {
  const hit = selected.hit;
  if (!hit) return [];
  if (hit.command_index === undefined && hit.autonomous_event_index === undefined)
    return [selected];
  const catalog = report.metadata_catalog!;
  const ability = catalog[hit.metadata_id].action.ability_id;
  return events.filter(
    ({ hit: other }) =>
      other &&
      other.actor_index === hit.actor_index &&
      other.command_index === hit.command_index &&
      other.cast_instance === hit.cast_instance &&
      other.autonomous_event_index === hit.autonomous_event_index &&
      other.switch_origin?.kind === hit.switch_origin?.kind &&
      // Break generations are local to each target's gauge.
      (!hit.break_contribution || other.target_index === hit.target_index) &&
      other.break_contribution?.generation === hit.break_contribution?.generation &&
      catalog[other.metadata_id].action.ability_id === ability,
  );
}

export function castDamage(hits: ReplayEvent[]) {
  return hits.reduce((sum, e) => sum + BigInt(e.hit!.rounded_damage), 0n);
}
