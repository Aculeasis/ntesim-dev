import type { SourceExecution } from '../../domain/contracts/source';
import type { TrialResult } from '../../domain/contracts/trials';

type TrialResultInputs = Pick<
  TrialResult,
  'party' | 'compiled' | 'samples' | 'trials' | 'aggregate' | 'partial'
> & { execution: SourceExecution };

export function assembleTrialResult({ execution, ...inputs }: TrialResultInputs): TrialResult {
  return {
    ...inputs,
    request: execution.request,
    report: execution.report,
    actionLocations: execution.action_locations,
    occurrences: execution.occurrences,
    warnings: [],
  };
}
