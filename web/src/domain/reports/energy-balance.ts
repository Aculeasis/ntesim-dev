import type { EnergyGrant, ScenarioReport, TraceEvent } from '../contracts/report';
import type { ExactFraction } from '../contracts/ratio';
import { exactFraction, equalExact } from './validation-support';

export const zeroCarry = { numerator: 0n, denominator: 1n };

export interface EnergyPoolState {
  timepiece: boolean;
  energy: number;
  capacity: number;
  initial: number;
  granted: number;
  overflow: number;
  spent: number;
  chargeRemainder: { numerator: bigint; denominator: bigint };
}

export function chargeRemainder(value: EnergyGrant['charge_remainder_before'] | undefined) {
  try {
    const parsed = value ? exactFraction(value) : zeroCarry;
    if (parsed.numerator < 0n || parsed.numerator >= parsed.denominator)
      throw new Error('outside [0, 1)');
    return parsed;
  } catch {
    throw new Error('Invalid exact energy charge remainder.');
  }
}

function whole(value: ExactFraction) {
  const { numerator, denominator } = exactFraction(value);
  return Number(numerator / denominator);
}

// Passive recovery between receipts is not an ordinary grant. Start the
// transition at the exact pre-Charge balance recorded by the Timepiece.
export function timepieceChargeBefore(event: TraceEvent, grant: EnergyGrant) {
  const data = event.data;
  if (
    grant.source !== 'reaction_charge' ||
    (event.event_kind !== 'hotori_timepiece_charge' &&
      event.event_kind !== 'shinku_passive1_back_charge') ||
    event.from_actor !== grant.source_actor_index ||
    event.to_actor !== grant.recipient_actor_index ||
    !data?.exact_before ||
    !data.exact_after ||
    !data.exact_delta ||
    !data.exact_overflow ||
    data.exact_raw !== `${grant.gross}/1` ||
    whole(data.exact_after) !== grant.energy_after ||
    whole(data.exact_overflow) !== grant.overflow ||
    grant.charge_basis ||
    grant.hit_basis ||
    grant.charge_remainder_before ||
    grant.charge_remainder_after
  )
    throw new Error('Invalid Timepiece Charge receipt.');
  return whole(data.exact_before);
}

export function validateFinalEnergy(
  states: ScenarioReport['final_actor_states'],
  pools: Map<number, EnergyPoolState>,
) {
  for (const state of states) {
    const actor = pools.get(state.slot)!;
    const finalCarry = chargeRemainder(state.charge_remainder);
    for (const value of [
      state.energy,
      state.granted_energy,
      state.overflow_energy,
      state.spent_energy,
    ])
      if (!Number.isSafeInteger(value) || value < 0)
        throw new Error('Invalid energy ledger units.');
    if (actor.timepiece) {
      const exact = state.fractional_resources?.['hotori.timepiece'] as
        | {
            current: EnergyGrant['charge_basis'];
            initial: EnergyGrant['charge_basis'];
            capacity: EnergyGrant['charge_basis'];
            conserved: boolean;
          }
        | undefined;
      if (exact?.conserved !== true || !exact.current || !exact.initial || !exact.capacity)
        throw new Error('Missing conserved Hotori Energy balance.');
      if (
        whole(exact.current) !== state.energy ||
        whole(exact.initial) !== state.initial_energy ||
        whole(exact.capacity) !== state.energy_capacity ||
        actor.spent !== state.spent_energy ||
        state.initial_energy + state.granted_energy !==
          state.energy + state.spent_energy + state.overflow_energy
      )
        throw new Error('Hotori Energy does not reconcile with the final balance.');
      continue;
    }
    if (
      actor.initial !== state.initial_energy ||
      actor.capacity !== state.energy_capacity ||
      actor.energy !== state.energy ||
      actor.granted !== state.granted_energy ||
      actor.overflow !== state.overflow_energy ||
      actor.spent !== state.spent_energy ||
      !equalExact(actor.chargeRemainder, finalCarry)
    )
      throw new Error('Typed energy receipts do not reconcile with the final ledger.');
  }
}
