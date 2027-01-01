import { RunWarnings } from '../features/simulation/RunWarnings';
import type { SourceLocation } from '../domain/contracts/script';
import { tr } from '../domain/locale';
import { withoutName } from '../domain/script-name';
import type { ConfigState } from '../features/editor/useConfig';
import { FailureReport } from '../features/results/FailureReport';
import { RunProgress } from '../features/simulation/RunProgress';
import { resumablePrefix, type SimulationState } from '../features/simulation/useSimulation';
import type { TrialRecovery } from '../features/simulation/useTrialRecovery';
import type { useWorkspaceView } from './useWorkspaceView';

export function RunFeedback({
  run,
  config,
  recovery,
  busy,
  workspace,
  onReveal,
}: {
  onReveal: (location: SourceLocation) => void;
  run: SimulationState;
  config: ConfigState;
  recovery: TrialRecovery;
  busy: boolean;
  workspace: ReturnType<typeof useWorkspaceView>;
}) {
  const { view, setView, setSampling } = workspace;
  const resume = () => {
    workspace.show('results');
    void run.resume();
  };
  const changed =
    run.status !== 'idle' &&
    config.source !== run.source &&
    withoutName(config.source) !== withoutName(run.source);
  return (
    <>
      {run.failedTrial ? (
        <FailureReport
          key={run.runId}
          run={run}
          recovery={recovery}
          canRetry={!!config.compiled}
          onReveal={() => {
            setView('config');
            recovery.show();
          }}
          busy={busy}
          onBusy={setSampling}
        />
      ) : (
        <RunProgress
          run={run}
          draftChanged={changed}
          onResume={!busy && resumablePrefix(run.status, run.result) ? resume : undefined}
          onRetry={
            !busy && config.compiled && config.source === run.source ? workspace.start : undefined
          }
        />
      )}
      <RunWarnings
        key={`warnings-${run.runId}`}
        result={run.result}
        failed={run.failedTrial?.execution}
        draft={
          changed
            ? view === 'config'
              ? tr('Draft changed · Run to update results.')
              : tr(
                  'This run uses a different script. Settings and script actions apply to the draft.',
                )
            : undefined
        }
        onReveal={config.source === run.source ? onReveal : undefined}
      />
    </>
  );
}
