import { duration, tr } from '../locale';
import { ACTION_LABELS } from '../contracts/action-role';
import type {
  ActionMetadataReceipt,
  EnergyFanout,
  EnergyGrant,
  EnergySpend,
  HitReceipt,
  InputActionRole,
  ScenarioReport,
  TraceEvent,
} from '../contracts/report';
import { resolveOwnerSlot } from '../reports/event-owner';
import { branchTitle, resolveAbilityTitle } from '../reports/source-label';
import { display } from '../localization';

function actionLabel(ability: string, role?: InputActionRole | null) {
  if (role === 'critical_riposte') return tr('Critical Riposte');
  if (role === 'parry_attack') return tr('Parry Attack');
  return resolveAbilityTitle(ability);
}

export type DamageInterval = { start: number; end: number; last: boolean };

export interface ReplayEvent {
  index: number;
  time: number;
  kind: string;
  owner: number | null;
  frameIndex: number;
  hit?: HitReceipt;
  trace?: TraceEvent;
  /** One marker per cast or standalone player input, never per delivered hit. */
  actionCommand?: number;
  blockedCommand?: number;
  admitted?: EnergySpend;
  grant?: EnergyGrant;
  fanout?: EnergyFanout;
  primarySlot?: ActionMetadataReceipt['primary_slot'];
  inputRole?: InputActionRole | null;
  actor: string;
  detail: string;
  action: string;
}

export function replayEvents(
  report: ScenarioReport,
  admissions: ReadonlyMap<EnergySpend, ActionMetadataReceipt>,
): ReplayEvent[] {
  const catalog = report.metadata_catalog ?? [];
  const inputs = new Map(report.player_input_receipts?.map((e) => [e.command_index, e]));
  function boundInput(command: number, actor: number, ability: string) {
    const input = inputs.get(command);
    if (input?.actor_index !== actor) return;
    if (input.ability_id === ability || input.input === 'special') return input;
  }
  function standaloneInput(trace: TraceEvent) {
    const command = trace.data?.command_index;
    if (command === undefined) return;
    const input = inputs.get(command);
    if (input?.input === trace.event_kind && input.actor_index === trace.from_actor) return input;
  }
  const events: ReplayEvent[] = [];
  const blocks = report.rotation_blocks ?? [];
  let blockIndex = 0;
  let traceEnd = 0,
    hitsEnd = 0;
  for (const [frameIndex, frame] of report.state_timeline.entries()) {
    if (frameIndex === 0) continue;
    // Unchanged event boundaries may be omitted. A failed press belongs to
    // the state before the next retained event and is never an admitted cast.
    const ordinal = frame.boundary.kind === 'event' ? frame.boundary.ordinal : Infinity;
    while (blockIndex < blocks.length && blocks[blockIndex].event_ordinal <= ordinal) {
      const block = blocks[blockIndex++];
      events.push({
        frameIndex: block.event_ordinal === ordinal ? frameIndex : frameIndex - 1,
        index: events.length,
        time: block.time_us,
        kind: 'rotation_warning',
        owner: block.actor_index,
        blockedCommand: block.command_index,
        actor: display.actor(block.actor_index, report.final_actor_states),
        action:
          block.action +
          ' · ' +
          (block.skipped ? tr('Skipped') : tr('Waited {0}', duration(block.wait_us))),
        detail: block.message,
      });
    }
    // Trace and hit arrays have separate native prefix identities. Do not pair
    // them by parsing diagnostic prose or claiming callback order within a frame.
    for (const trace of report.trace.slice(traceEnd, frame.trace_end)) {
      const change = trace.energy_change;
      const admitted = change?.source === 'ability_cost' ? change : undefined;
      const grant = change?.source !== 'ability_cost' ? change : undefined;
      const fanout = trace.energy_fanout;
      const linkedHit =
        trace.hit_index === undefined ? undefined : report.hit_receipts[trace.hit_index];
      const action = admitted ? admissions.get(admitted) : undefined;
      const input = admitted
        ? boundInput(admitted.command_index, admitted.recipient_actor_index, admitted.ability_id)
        : standaloneInput(trace);
      const owner = resolveOwnerSlot(trace, linkedHit) ?? null;
      events.push({
        frameIndex,
        index: events.length,
        time: trace.time_us,
        kind: trace.event_kind,
        owner,
        trace,
        actionCommand: admitted?.command_index ?? input?.command_index,
        admitted,
        grant,
        fanout,
        primarySlot: action?.primary_slot,
        inputRole: action?.input_role,
        ...display.event(
          trace,
          report.final_actor_states,
          linkedHit,
          linkedHit ? catalog[linkedHit.metadata_id]?.action.ability_id : undefined,
        ),
        ...(input
          ? { action: tr(ACTION_LABELS[input.input]) }
          : admitted
            ? { action: actionLabel(admitted.ability_id, action?.input_role) }
            : {}),
      });
    }
    for (const hit of report.hit_receipts.slice(hitsEnd, frame.hits_end)) {
      const hitMetadata = catalog[hit.metadata_id];
      const input =
        hit.command_index === undefined
          ? undefined
          : boundInput(hit.command_index, hit.actor_index, hitMetadata.action.ability_id);
      events.push({
        frameIndex,
        index: events.length,
        time: hit.time_us,
        kind: 'damage_receipt',
        owner: hit.actor_index,
        hit,
        actor: display.actor(hit.actor_index, report.final_actor_states),
        action: hit.break_contribution
          ? tr('Break')
          : input
            ? tr(ACTION_LABELS[input.input])
            : (branchTitle(hitMetadata.packet.damage_effect_id) ??
              actionLabel(hitMetadata.action.ability_id, hitMetadata.action.input_role)),
        primarySlot: hitMetadata?.action.primary_slot,
        inputRole: hitMetadata?.action.input_role,
        detail: tr('Target {0} · {1} damage', hit.target_index + 1, hit.rounded_damage),
      });
    }
    events.push({
      index: events.length,
      time: frame.time_us,
      kind: 'state_boundary',
      owner: null,
      frameIndex,
      actor: tr('Team / system'),
      action: tr('State {0}', frameIndex),
      detail: tr(
        '{0} · {1} hits · {2} healing receipts',
        frame.boundary.kind,
        frame.hits_end,
        frame.healing_end,
      ),
    });
    traceEnd = frame.trace_end;
    hitsEnd = frame.hits_end;
  }
  return events;
}
