import { tr } from '../../domain/locale';
import type { SimulationState } from './useSimulation';
import { format } from '../../components/ui/format';
function stageLabel(run: SimulationState) {
  const { status, result, stage, failure } = run;
  if (failure) return tr('Execution failed: {0}', failure);
  if (status === 'running') {
    const workers = /^Simulating across (\d+) workers\.\.\.$/.exec(stage);
    if (workers) return tr('Simulating across {0} workers...', workers[1]);
    const counts = /^(Running|Completed) (\d+ \/ \d+)$/.exec(stage);
    if (!counts) return tr(stage);
    return counts[1] === 'Running' ? tr('Running {0}', counts[2]) : tr('Completed {0}', counts[2]);
  }
  if (!result) return status === 'stopped' ? tr('Simulation stopped') : tr(stage);
  const counts = tr('{0} / {1} iterations', result.aggregate.completed, result.trials);
  if (status === 'stopped') return tr('Simulation stopped · {0}', counts);
  return status === 'partial' ? tr('Partial results · {0}', counts) : tr('Completed {0}', counts);
}
export function RunProgress({ run }: { run: SimulationState }) {
  if (run.status === 'idle') return null;
  return (
    <div
      id="run-status-panel"
      className={`run-status-panel ${run.status === 'running' ? 'running' : ''}`}
    >
      <div className="run-message">
        <span className="spinner" />
        <strong id="run-status" role="status">
          {stageLabel(run)}
        </strong>
        <span id="run-clock">
          {run.result
            ? tr(
                '{0} ms · {1} trials/s',
                format(run.result.aggregate.elapsed_ms, 1),
                format(run.result.aggregate.trials_per_second),
              )
            : ''}
        </span>
      </div>
      <progress
        id="run-progress"
        max="100"
        value={run.progress}
        aria-label={tr('Completed trials')}
      />
    </div>
  );
}
