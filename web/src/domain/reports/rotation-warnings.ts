import {
  ROTATION_WARNING_KINDS,
  type RotationWarning,
  type ScenarioReport,
} from '../contracts/report';
import type { ScenarioRequest } from '../contracts/scenario';
import { sameObservation } from './identity';

function invalid(): never {
  throw new Error('Invalid simulation report data for rotation warnings.');
}

function count(n: number, min = 0, max = Number.MAX_SAFE_INTEGER) {
  return Number.isSafeInteger(n) && n >= min && n <= max;
}

export function validateRotationWarnings(
  warnings: RotationWarning[] = [],
  slots: number,
  completed: number,
) {
  if (!Array.isArray(warnings)) invalid();
  const categories = new Set<string>();
  for (const warning of warnings) {
    if (
      !warning ||
      !ROTATION_WARNING_KINDS.includes(warning.category) ||
      categories.has(warning.category) ||
      !count(warning.affected_trials, 1, completed) ||
      !Array.isArray(warning.actors) ||
      !warning.actors.length
    )
      invalid();
    categories.add(warning.category);
    const actors = new Set<number>();
    for (const actor of warning.actors) {
      if (
        !actor ||
        !count(actor.actor_index, 0, slots - 1) ||
        actors.has(actor.actor_index) ||
        !count(actor.affected_trials, 1, warning.affected_trials) ||
        !count(actor.wait_us) ||
        !count(actor.skipped) ||
        (!actor.wait_us && !actor.skipped) ||
        typeof actor.example !== 'string' ||
        typeof actor.more_lines !== 'boolean' ||
        !Array.isArray(actor.lines) ||
        !count(actor.lines.length, 1, 5) ||
        new Set(actor.lines).size !== actor.lines.length ||
        !actor.lines.every((line) => count(line, 1))
      )
        invalid();
      actors.add(actor.actor_index);
    }
  }
}

export function validateRotationBlocks(request: ScenarioRequest, report: ScenarioReport) {
  validateRotationWarnings(report.rotation_warnings, request.actors.length, 1);
  const { rotation_blocks: indexed = {} } = request;
  const { rotation_blocks: blocks = [] } = report;
  if (
    !indexed ||
    typeof indexed !== 'object' ||
    Array.isArray(indexed) ||
    !Array.isArray(blocks) ||
    Object.keys(indexed).length !== blocks.length
  )
    invalid();
  let ordinal = 0;
  let previous = -1;
  for (const block of blocks) {
    if (!block || !count(block.command_index, previous + 1, request.actions.length - 1)) invalid();
    const command = request.actions[block.command_index];
    const actor =
      command?.kind === 'switch_actor'
        ? command.target_actor_index
        : command?.kind === 'invoke_ability' || command?.kind === 'player_input'
          ? command.actor_index
          : undefined;
    if (
      !count(block.actor_index, 0, request.actors.length - 1) ||
      actor !== block.actor_index ||
      !count(block.event_ordinal, ordinal + 1, report.total_events_processed) ||
      !count(block.time_us, 0, report.absolute_elapsed_us) ||
      block.time_us !== command.timestamp_us ||
      !count(block.wait_us, 0, report.absolute_elapsed_us - block.time_us) ||
      block.skipped !== (block.wait_us === 0) ||
      !count(block.line, 1) ||
      typeof block.action !== 'string' ||
      typeof block.message !== 'string' ||
      !ROTATION_WARNING_KINDS.includes(block.category) ||
      !sameObservation(indexed[block.command_index], block)
    )
      invalid();
    ordinal = block.event_ordinal;
    previous = block.command_index;
  }
}
