import type { ScenarioReport } from '../contracts/report';
import type { LiveBranch, LiveEnergyWait, ScenarioRequest } from '../contracts/scenario';

const nonnegative = (value: number) => Number.isSafeInteger(value) && value >= 0;

export function validateLiveBranchReceipts(
  request: ScenarioRequest,
  branches: LiveBranch[],
  energyWaits: LiveEnergyWait[],
  report: ScenarioReport,
) {
  const receipts = report.live_branch_receipts ?? [],
    energyReceipts = report.live_energy_wait_receipts ?? [];
  if (!Array.isArray(receipts) || receipts.length > branches.length)
    throw new Error('Invalid live branch receipt ledger.');
  if (!Array.isArray(energyReceipts) || energyReceipts.length > energyWaits.length)
    throw new Error('Invalid live energy wait receipt ledger.');

  const end = report.absolute_elapsed_us;
  const defeated = () =>
    report.final_target_states.length > 0 &&
    report.final_target_states.every((target) => target.hp_current === 0);
  let branchIndex = 0,
    waitIndex = 0,
    shift = 0,
    lastTime = 0;
  while (branchIndex < branches.length || waitIndex < energyWaits.length) {
    // At a shared action boundary all energy gates release before its branches.
    const branch = branches[branchIndex],
      wait = energyWaits[waitIndex],
      isGate = wait && (!branch || wait.after_action_index <= branch.after_action_index);
    const instruction = isGate ? wait : branch,
      observation = isGate ? energyReceipts[waitIndex] : receipts[branchIndex],
      expected = instruction.timestamp_us + shift;
    if (!nonnegative(expected) || expected < lastTime)
      throw new Error('Invalid live program schedule.');
    if (!observation) {
      if (branchIndex !== receipts.length || waitIndex !== energyReceipts.length)
        throw new Error('Live observation follows a missing instruction.');
      // A time endpoint clips new admissions. Defeating all targets can also
      // complete the run before a same-time gate or branch is processed.
      const clipped =
        expected === end &&
        report.pending_events > 0 &&
        (defeated() ||
          (!isGate &&
            request.stop !== 'victory' &&
            report.relative_elapsed_us === report.relative_duration_us));
      if (report.execution_completed && expected <= end && !clipped)
        throw new Error('Completed live program is missing a receipt.');
      return;
    }
    if (
      expected > end ||
      ![observation.after_action_index, observation.source_line, observation.source_column].every(
        nonnegative,
      ) ||
      observation.after_action_index !== instruction.after_action_index ||
      observation.source_line !== instruction.source_line ||
      observation.source_column !== instruction.source_column
    )
      throw new Error('Live observation differs from the compiled instruction.');

    if (isGate) {
      const receipt = energyReceipts[waitIndex++],
        resumed = receipt.resumed_time_us,
        energy = receipt.energy_at_resume;
      if (
        receipt.started_time_us !== expected ||
        ![receipt.actor_index, receipt.energy_at_start, receipt.energy_at_least].every(
          nonnegative,
        ) ||
        receipt.actor_index !== wait.actor_index ||
        receipt.energy_at_least !== wait.energy_at_least ||
        (receipt.energy_at_start >= wait.energy_at_least && resumed !== expected)
      )
        throw new Error('Live energy wait receipt differs from the compiled program.');
      if (resumed === null) {
        if (
          energy !== null ||
          (report.execution_completed && !defeated()) ||
          branchIndex < receipts.length ||
          waitIndex < energyReceipts.length
        )
          throw new Error('Live program progressed past an unresolved energy wait.');
        return;
      }
      if (
        !nonnegative(resumed) ||
        resumed < expected ||
        resumed > end ||
        energy === null ||
        !nonnegative(energy) ||
        energy < receipt.energy_at_least
      )
        throw new Error('Live energy wait resumed without a valid settled threshold.');
      lastTime = resumed;
      shift += resumed - expected;
    } else {
      const receipt = receipts[branchIndex++],
        declared = branch.condition,
        observed = receipt.condition;
      if (
        receipt.time_us !== expected ||
        ![
          receipt.observer_actor_index,
          receipt.observed_value,
          receipt.selected_wait_us,
          receipt.baseline_wait_us,
        ].every(nonnegative) ||
        observed?.kind !== declared.kind ||
        observed.threshold !== declared.threshold ||
        (declared.kind === 'target_hp_below' &&
          (observed.kind !== 'target_hp_below' ||
            observed.target_index !== declared.target_index)) ||
        receipt.baseline_wait_us !== branch.wait_if_below_us ||
        receipt.selected_wait_us !==
          (receipt.observed_value < declared.threshold
            ? branch.wait_if_below_us
            : branch.wait_otherwise_us)
      )
        throw new Error('Live branch receipt differs from the compiled program or observation.');
      lastTime = expected;
      shift += receipt.selected_wait_us - receipt.baseline_wait_us;
    }
    if (!Number.isSafeInteger(shift)) throw new Error('Invalid live program delay.');
  }
}
