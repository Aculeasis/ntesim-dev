import type { PlayerInputReceipt, ScenarioReport } from '../contracts/report';
import type { ScenarioRequest } from '../contracts/scenario';
import { exactFraction, expectedActionTime } from './validation-support';

export function validateStaminaTransport(
  request: ScenarioRequest,
  report: ScenarioReport,
  inputs: PlayerInputReceipt[],
) {
  const state = report.combat_stamina;
  if (Boolean(request.combat_stamina) !== Boolean(state))
    throw new Error('Combat stamina profile/report presence differs.');
  if (!state || !request.combat_stamina) return;
  for (const key of ['capacity', 'initial', 'use_efficiency', 'recovery_rate'] as const) {
    const expected = exactFraction(request.combat_stamina[key]);
    const actual = exactFraction(state.profile[key]);
    if (actual.numerator !== expected.numerator || actual.denominator !== expected.denominator)
      throw new Error('Combat stamina profile differs from its request.');
  }
  for (const value of [state.current, state.total_spent, state.total_recovered]) {
    if (exactFraction(value).numerator < 0n) throw new Error('Invalid exact stamina observation.');
  }
  if (
    !Number.isSafeInteger(state.recovery_ready_at_us) ||
    state.recovery_ready_at_us < 0 ||
    state.updated_at_us !== report.final_buff_state.time_us ||
    !Array.isArray(state.spends)
  )
    throw new Error('Invalid combat stamina clock/receipt ledger.');
  const paidInputs = new Set<number>();
  const byCommand = new Map(inputs.map((receipt) => [receipt.command_index, receipt]));
  const abilities = new Set(
    (report.action_metadata_ledger ?? []).flatMap((entry) => entry.command_indices),
  );
  for (const spend of state.spends) {
    const index = spend.command_index;
    const input = byCommand.get(index);
    const command = request.actions[index];
    const start = expectedActionTime(request, report, index);
    // An ability such as Mint's held Normal pays at successive spin contacts.
    const continuingCost =
      command?.kind === 'invoke_ability' &&
      command.actor_index === spend.actor_index &&
      abilities.has(index) &&
      start !== undefined &&
      start <= spend.time_us &&
      spend.time_us <= report.absolute_elapsed_us;
    const admissionCost =
      input?.input === 'dash' &&
      input.actor_index === spend.actor_index &&
      !paidInputs.has(index) &&
      start === spend.time_us;
    if (!continuingCost && !admissionCost)
      throw new Error('Combat stamina spend differs from its admitted input.');
    for (const value of [spend.amount, spend.before, spend.after]) {
      if (exactFraction(value).numerator < 0n) throw new Error('Invalid exact stamina receipt.');
    }
    if (admissionCost) paidInputs.add(index);
  }
  if (inputs.some((receipt) => receipt.input === 'dash' && !paidInputs.has(receipt.command_index)))
    throw new Error('Missing combat stamina spend for admitted dash.');
}
