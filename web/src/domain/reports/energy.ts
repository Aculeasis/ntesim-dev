import type {
  ActionMetadataReceipt,
  EnergyGrant,
  EnergySpend,
  ScenarioReport,
  TraceEvent,
} from '../contracts/report';
import type { ScenarioRequest } from '../contracts/scenario';
import { exactFraction, equalExact, expectedActionTime } from './validation-support';
import { energySourceDetails } from './energy-sources';
import {
  chargeRemainder,
  timepieceChargeBefore,
  validateFinalEnergy,
  zeroCarry,
  type EnergyPoolState,
} from './energy-balance';

function nonnegativeExact(value: EnergyGrant['charge_basis'], message: string) {
  if (value === undefined) return;
  let parsed: { numerator: bigint; denominator: bigint };
  try {
    parsed = exactFraction(value);
  } catch {
    throw new Error(message);
  }
  if (parsed.numerator < 0n) throw new Error(message);
}

function applyGrantReceipt(
  pools: Map<number, EnergyPoolState>,
  request: ScenarioRequest,
  grant: EnergyGrant,
  event: TraceEvent,
) {
  energySourceDetails(grant.source, event.event_kind);
  const actor = pools.get(grant.recipient_actor_index);
  const sourceActor = request.actors.find((a) => a.slot === grant.source_actor_index);
  const recipientActor = request.actors.find((a) => a.slot === grant.recipient_actor_index);
  const carryBefore = chargeRemainder(grant.charge_remainder_before),
    carryAfter = chargeRemainder(grant.charge_remainder_after);
  if (
    !actor ||
    !sourceActor ||
    !recipientActor ||
    ![
      grant.source_actor_index,
      grant.recipient_actor_index,
      grant.energy_before,
      grant.gross,
      grant.retained,
      grant.overflow,
      grant.energy_after,
    ].every((value) => Number.isSafeInteger(value) && value >= 0)
  )
    throw new Error('Invalid typed energy ownership or units.');
  const before = actor.timepiece ? timepieceChargeBefore(event, grant) : actor.energy;
  nonnegativeExact(grant.charge_basis, 'Invalid packet energy basis.');
  if (grant.hit_basis) {
    nonnegativeExact(grant.hit_basis.base, 'Invalid packet energy basis.');
    nonnegativeExact(grant.hit_basis.distribution, 'Invalid packet energy basis.');
  }
  if (
    grant.energy_before !== before ||
    !equalExact(carryBefore, actor.chargeRemainder) ||
    grant.retained + grant.overflow !== grant.gross ||
    grant.energy_after > actor.capacity ||
    grant.energy_after !== before + grant.retained
  )
    throw new Error('Typed energy transition does not reconcile with its pool.');
  actor.energy = grant.energy_after;
  actor.chargeRemainder = carryAfter;
  actor.granted += grant.gross;
  actor.overflow += grant.overflow;
}

export function validateEnergy(request: ScenarioRequest, report: ScenarioReport) {
  const pools = new Map<number, EnergyPoolState>(
    request.actors.map((actor) => [
      actor.slot,
      {
        timepiece: actor.character_id === 'character:1052',
        energy: actor.initial_energy,
        capacity: actor.energy_capacity,
        initial: actor.initial_energy,
        granted: 0,
        overflow: 0,
        spent: 0,
        chargeRemainder: zeroCarry,
      },
    ]),
  );
  const admissionKey = (command: number, actor: number, ability: string) =>
    `${command}:${actor}:${ability}`;
  // Carry the validated match into replay for each individual trace receipt.
  const admitted = new Map<EnergySpend, ActionMetadataReceipt>();
  const entryTimes = new Map<string, number>();
  for (const event of report.trace) {
    if (
      event.event_kind === 'owner_entry' &&
      event.data?.command_index !== undefined &&
      event.data.ability_id !== undefined
    ) {
      const key = admissionKey(event.data.command_index, event.active_actor, event.data.ability_id);
      if (entryTimes.has(key) && entryTimes.get(key) !== event.time_us)
        throw new Error('Conflicting owner entry times.');
      entryTimes.set(key, event.time_us);
    }
  }
  const occurrences = new Map<
    string,
    { action: ActionMetadataReceipt; support: boolean; remaining: number }
  >();
  for (const entry of report.action_metadata_ledger ?? []) {
    const action = report.metadata_catalog?.[entry.metadata_id]?.action;
    if (!action) throw new Error('Missing admitted action metadata.');
    const support = entry.switch_origin?.kind === 'support';
    for (const command of entry.command_indices) {
      const key = admissionKey(command, entry.actor_index, entry.ability_id);
      const previous = occurrences.get(key);
      if (!previous) occurrences.set(key, { action, support, remaining: 1 });
      else {
        if (
          previous.support !== support ||
          previous.action.input_role !== action.input_role ||
          previous.action.primary_slot !== action.primary_slot
        )
          throw new Error('Conflicting admitted action metadata.');
        previous.remaining++;
      }
    }
  }
  const branchReceipts = report.live_branch_receipts ?? [],
    energyWaitReceipts = report.live_energy_wait_receipts ?? [],
    resumedEnergyWaitReceipts = energyWaitReceipts.filter(
      (receipt) => receipt.resumed_time_us !== null,
    );
  let branchMarkerIndex = 0,
    energyWaitStartMarkerIndex = 0,
    energyWaitResumeMarkerIndex = 0;
  let pendingEnergyWait: (typeof energyWaitReceipts)[number] | undefined;
  for (const event of report.trace) {
    const hasEnergyReceipt = Boolean(event.energy_change || event.energy_fanout);
    if (event.energy_change && event.energy_fanout)
      throw new Error('Trace event cannot carry both energy_change and energy_fanout.');
    if (event.event_kind === 'live_branch') {
      const receipt = branchReceipts[branchMarkerIndex++];
      if (!receipt) throw new Error('Live branch trace marker has no matching receipt.');
      const nextGate = energyWaitReceipts[energyWaitStartMarkerIndex];
      if (
        pendingEnergyWait ||
        (nextGate && nextGate.after_action_index <= receipt.after_action_index) ||
        event.phase !== 'Observation' ||
        hasEnergyReceipt ||
        event.time_us !== receipt.time_us ||
        event.active_actor !== receipt.observer_actor_index ||
        event.data?.condition !== receipt.condition.kind ||
        event.data.amount !== receipt.observed_value ||
        event.data.threshold !== receipt.condition.threshold ||
        event.data.delay_us !== receipt.selected_wait_us ||
        (receipt.condition.kind === 'target_hp_below'
          ? event.data.target_index !== receipt.condition.target_index
          : event.from_actor !== receipt.observer_actor_index)
      )
        throw new Error('Live branch receipt differs from its observation trace.');
      if (receipt.condition.kind === 'active_actor_energy_below') {
        const actor = pools.get(event.active_actor);
        if (!actor || (!actor.timepiece && receipt.observed_value !== actor.energy))
          throw new Error('Live energy branch observation differs from the typed energy ledger.');
      }
    } else if (event.event_kind === 'live_energy_wait_started') {
      if (pendingEnergyWait)
        throw new Error('Live energy wait start marker overlaps an unresolved wait.');
      const receipt = energyWaitReceipts[energyWaitStartMarkerIndex++],
        actor = receipt && pools.get(receipt.actor_index);
      if (!receipt) throw new Error('Live energy wait start marker has no matching receipt.');
      const nextBranch = branchReceipts[branchMarkerIndex];
      if (
        (nextBranch && nextBranch.after_action_index < receipt.after_action_index) ||
        event.phase !== 'Observation' ||
        hasEnergyReceipt ||
        event.time_us !== receipt.started_time_us ||
        event.from_actor !== receipt.actor_index ||
        event.data?.threshold !== receipt.energy_at_least ||
        event.data.energy !== receipt.energy_at_start ||
        !actor ||
        (!actor.timepiece && receipt.energy_at_start !== actor.energy)
      )
        throw new Error('Live energy wait start receipt differs from its trace observation.');
      pendingEnergyWait = receipt;
    } else if (event.event_kind === 'live_energy_wait_resumed') {
      const receipt = resumedEnergyWaitReceipts[energyWaitResumeMarkerIndex++],
        actor = receipt && pools.get(receipt.actor_index);
      if (!receipt) throw new Error('Live energy wait resume marker has no matching receipt.');
      if (pendingEnergyWait !== receipt)
        throw new Error('Live energy wait resume marker has no matching start.');
      if (
        event.phase !== 'Observation' ||
        hasEnergyReceipt ||
        event.time_us !== receipt.resumed_time_us ||
        event.from_actor !== receipt.actor_index ||
        event.data?.threshold !== receipt.energy_at_least ||
        event.data.delay_us !== event.time_us - receipt.started_time_us ||
        event.data.energy !== receipt.energy_at_resume ||
        !actor ||
        (!actor.timepiece && receipt.energy_at_resume !== actor.energy)
      )
        throw new Error('Live energy wait resume receipt differs from its trace observation.');
      pendingEnergyWait = undefined;
    }
    const change = event.energy_change;
    if (event.event_kind === 'invoke_ability' || event.event_kind === 'utility_ability') {
      if (!change || change.source !== 'ability_cost' || event.energy_fanout)
        throw new Error('Missing typed admitted energy cost receipt.');
      const actor = pools.get(change.recipient_actor_index);
      const carryBefore = chargeRemainder(change.charge_remainder_before),
        carryAfter = chargeRemainder(change.charge_remainder_after);
      const command = request.actions[change.command_index];
      const key = admissionKey(
        change.command_index,
        change.recipient_actor_index,
        change.ability_id,
      );
      const occurrence = occurrences.get(key);
      const supportSwitch = command?.kind === 'switch_actor' && occurrence?.support;
      const commandActor =
        command?.kind === 'switch_actor'
          ? command.target_actor_index
          : command && 'actor_index' in command
            ? command.actor_index
            : undefined;
      const before = actor?.timepiece ? change.energy_before : actor?.energy;
      const requestCost = command?.kind === 'invoke_ability' ? command.energy_cost : 0;
      if (
        !actor ||
        ![
          change.source_actor_index,
          change.recipient_actor_index,
          change.command_index,
          change.energy_before,
          change.spent,
          change.energy_after,
        ].every((value) => Number.isSafeInteger(value) && value >= 0) ||
        !command ||
        (command.kind !== 'invoke_ability' && command.kind !== 'player_input' && !supportSwitch) ||
        commandActor !== change.recipient_actor_index ||
        change.source_actor_index !== change.recipient_actor_index ||
        event.active_actor !== change.recipient_actor_index ||
        (command.kind === 'invoke_ability' && command.ability_id !== change.ability_id) ||
        (!actor.timepiece && requestCost !== change.spent) ||
        event.time_us !==
          ((supportSwitch ? entryTimes.get(key) : undefined) ??
            expectedActionTime(request, report, change.command_index)) ||
        !occurrence ||
        occurrence.remaining === 0 ||
        change.energy_before !== before ||
        !equalExact(carryBefore, actor.chargeRemainder) ||
        !equalExact(carryAfter, actor.chargeRemainder) ||
        before === undefined ||
        before > actor.capacity ||
        change.spent > before ||
        change.energy_after !== before - change.spent
      )
        throw new Error('Invalid admitted energy cost receipt.');
      occurrence.remaining--;
      admitted.set(change, occurrence.action);
      actor.energy = change.energy_after;
      actor.spent += change.spent;
      continue;
    }
    if (change) {
      if (change.source === 'ability_cost')
        throw new Error('Energy cost outside action admission.');
      applyGrantReceipt(pools, request, change, event);
    } else if (event.energy_fanout) {
      const fanout = event.energy_fanout;
      if (!Array.isArray(fanout.recipients) || fanout.recipients.length === 0)
        throw new Error('Invalid typed energy fanout.');
      nonnegativeExact(fanout.base, 'Invalid packet energy basis.');
      const seenRecipients = new Set<number>();
      for (const recipient of fanout.recipients) {
        if (seenRecipients.has(recipient.recipient_actor_index))
          throw new Error('Duplicate recipient in typed energy fanout.');
        seenRecipients.add(recipient.recipient_actor_index);
        nonnegativeExact(recipient.distribution, 'Invalid packet energy basis.');
        applyGrantReceipt(
          pools,
          request,
          {
            source: fanout.source,
            source_actor_index: fanout.source_actor_index,
            recipient_actor_index: recipient.recipient_actor_index,
            energy_before: recipient.energy_before,
            gross: recipient.gross,
            retained: recipient.retained,
            overflow: recipient.overflow,
            energy_after: recipient.energy_after,
            charge_remainder_before: recipient.charge_remainder_before,
            charge_remainder_after: recipient.charge_remainder_after,
            charge_basis: recipient.charge_basis,
          },
          event,
        );
      }
    }
  }
  if (branchMarkerIndex !== branchReceipts.length)
    throw new Error('Live branch markers do not match receipt count.');
  if (energyWaitStartMarkerIndex !== energyWaitReceipts.length)
    throw new Error('Live energy wait start markers do not match receipt count.');
  if (energyWaitResumeMarkerIndex !== resumedEnergyWaitReceipts.length)
    throw new Error('Live energy wait resume markers do not match receipt count.');
  for (const occurrence of occurrences.values()) {
    if (occurrence.remaining) throw new Error('Missing admitted energy cost observation.');
  }
  validateFinalEnergy(report.final_actor_states, pools);
  return admitted;
}
