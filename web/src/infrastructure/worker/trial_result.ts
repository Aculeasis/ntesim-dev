import { FLUSH_COST_RATIO, MAX_FLUSH_INTERVAL, MIN_FLUSH_INTERVAL } from './pool';
import type { SourceExecution } from '../../domain/contracts/source';
import type { TrialResult } from '../../domain/contracts/trials';

type TrialResultInputs = Pick<TrialResult, 'party' | 'compiled' | 'samples' | 'aggregate'> & {
  execution: SourceExecution;
};

export function assembleTrialResult({ execution, ...inputs }: TrialResultInputs): TrialResult {
  return {
    ...inputs,
    trials: inputs.compiled.trials,
    partial: inputs.samples.length < inputs.compiled.trials,
    request: execution.request,
    report: execution.report,
    actionLocations: execution.action_locations,
    occurrences: execution.occurrences,
    warnings: [],
  };
}

export function nextFlushInterval(flushCost: number): number {
  return Math.min(Math.max(flushCost * FLUSH_COST_RATIO, MIN_FLUSH_INTERVAL), MAX_FLUSH_INTERVAL);
}

export function formatChunkFailure(failedOffset: number, failure: SourceExecution): string {
  const diagnostic = failure.diagnostic;
  return `${diagnostic ? `Line ${diagnostic.loc.line}, column ${diagnostic.loc.column}: ` : ''}Trial ${failedOffset + 1} halted: ${diagnostic?.message ?? failure.report?.halt_diagnostic ?? 'execution is not eligible'}`;
}
