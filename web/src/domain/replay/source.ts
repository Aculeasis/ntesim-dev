import type { SourceExecution } from '../contracts/source';
import type { ReplayEvent } from './events';

/** Follow only recorded causal identities; autonomous initial state has no line. */
export function eventLocation(execution: SourceExecution, event: ReplayEvent | null) {
  let command = event?.actionCommand ?? event?.blockedCommand;
  const linked = event?.trace?.hit_index;
  let hit =
    event?.hit ?? (linked === undefined ? undefined : execution.report.hit_receipts[linked]);
  let index: number | undefined;
  const autonomous = execution.report.autonomous_events ?? [];
  for (
    let remaining = execution.report.hit_receipts.length + autonomous.length + 1;
    command === undefined && remaining > 0;
    remaining--
  ) {
    if (hit) {
      command = hit.command_index;
      if (command !== undefined) break;
      if (hit.parent_hit_index !== undefined) {
        hit = execution.report.hit_receipts[hit.parent_hit_index];
        continue;
      }
      index = hit.autonomous_event_index;
      hit = undefined;
      continue;
    }
    if (index === undefined) break;
    const trigger = autonomous[index]?.trigger;
    index = undefined;
    if (!trigger) break;
    switch (trigger.kind) {
      case 'action':
      case 'field_entry':
        command = trigger.command_index;
        break;
      case 'coordinated_hit':
        command = trigger.cast_command_index;
        break;
      case 'settled_hit':
        hit = execution.report.hit_receipts[trigger.hit_index];
        break;
      case 'owner_deadline':
        index = trigger.autonomous_event_index;
        break;
      case 'initial_state':
      case 'incoming_damage':
      case 'hp_cost':
      case 'vital_change':
        return null;
      default:
        trigger satisfies never;
        return null;
    }
  }
  return command === undefined ? null : (execution.action_locations[command] ?? null);
}
