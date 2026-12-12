import type { HitReceipt, ScenarioReport } from '../contracts/report';
import type { ScenarioRequest } from '../contracts/scenario';
import type { StructuralHpChange } from '../contracts/vitals';

interface TargetVitals {
  hp: number;
  max: number;
  changes: StructuralHpChange[];
  nextChange: number;
}

function settleStructuralChanges(target: TargetVitals, until: number) {
  while (target.nextChange < target.changes.length) {
    const change = target.changes[target.nextChange];
    // At a shared timestamp, the pre-change pool tells us which hits have settled.
    if (change.time_us > until || (change.time_us === until && change.hp_before !== target.hp))
      break;
    if (change.max_hp_before !== target.max || change.hp_before !== target.hp)
      throw new Error('Target structural HP change does not reconcile with the HP ledger.');
    target.max = change.max_hp_after;
    target.hp = change.hp_after;
    target.nextChange++;
  }
}

export function createTargetVitalsValidator(request: ScenarioRequest, report: ScenarioReport) {
  const targets = new Map<number, TargetVitals>(
    request.targets.map((target) => [
      target.target_index,
      { hp: target.hp_current, max: target.hp_max, changes: [], nextChange: 0 },
    ]),
  );
  const changes = report.structural_hp_changes;
  if (changes !== undefined && !Array.isArray(changes))
    throw new Error('Invalid structural HP change ledger.');
  let previousChangeTime = 0;
  for (const change of changes ?? []) {
    if (change?.recipient?.kind === 'actor') continue;
    const target = change?.recipient?.kind === 'target' && targets.get(change.recipient.index);
    if (
      !target ||
      !request.actors.some((actor) => actor.slot === change.source_actor_index) ||
      !Number.isSafeInteger(change.time_us) ||
      change.time_us < previousChangeTime ||
      change.time_us > report.absolute_elapsed_us ||
      (change.cause !== 'transfer' && change.cause !== 'combat_exit') ||
      !Number.isSafeInteger(change.max_hp_before) ||
      change.max_hp_before < 1 ||
      !Number.isSafeInteger(change.max_hp_after) ||
      change.max_hp_after < 1 ||
      !Number.isSafeInteger(change.hp_before) ||
      change.hp_before < 0 ||
      change.hp_before > change.max_hp_before ||
      change.hp_after !== Math.min(change.hp_before, change.max_hp_after)
    )
      throw new Error('Invalid target structural HP change receipt.');
    previousChangeTime = change.time_us;
    target.changes.push(change);
  }
  let previousTime = 0;
  return {
    settle(hit: HitReceipt, damage: { numerator: bigint; denominator: bigint }) {
      const target = targets.get(hit.target_index);
      if (
        !target ||
        !Number.isSafeInteger(hit.time_us) ||
        hit.time_us < previousTime ||
        !Number.isSafeInteger(target.hp) ||
        target.hp < 0 ||
        damage.numerator < 0n ||
        damage.denominator <= 0n
      )
        throw new Error('Invalid target HP settlement receipt or delivery order.');
      settleStructuralChanges(target, hit.time_us);
      if (
        (typeof hit.rounded_damage === 'number' && !Number.isSafeInteger(hit.rounded_damage)) ||
        (typeof hit.rounded_damage !== 'number' && typeof hit.rounded_damage !== 'string') ||
        !/^(?:0|[1-9]\d*)$/.test(String(hit.rounded_damage))
      )
        throw new Error('Invalid report rounded damage integer.');
      const rounded = BigInt(hit.rounded_damage);
      if (
        rounded < 0n ||
        rounded > (1n << 64n) - 1n ||
        !Number.isSafeInteger(hit.applied_hp_loss) ||
        hit.applied_hp_loss < 0 ||
        hit.applied_hp_loss > target.hp ||
        BigInt(hit.applied_hp_loss) > rounded
      )
        throw new Error('Invalid target HP loss observation.');
      // Rust owns quantization and overkill; replay reconciles recorded pool changes.
      target.hp -= hit.applied_hp_loss;
      previousTime = hit.time_us;
      return rounded;
    },
    finish(states: ScenarioReport['final_target_states']) {
      for (const state of states) {
        const target = targets.get(state.target_index);
        if (target) settleStructuralChanges(target, Infinity);
        if (
          !target ||
          !Number.isSafeInteger(state.hp_current) ||
          state.hp_current !== target.hp ||
          state.hp_max !== target.max
        )
          throw new Error('Final target HP does not reconcile with the hit receipt ledger.');
      }
    },
  };
}
