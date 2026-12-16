import { tr } from '../../domain/locale';
import { useEffect, useRef, useState } from 'react';
import { downloadFile } from '../../infrastructure/storage/files';
import { diagnosticMessage } from '../../components/ui/diagnostic';
import { errorMessage } from '../../components/ui/format';
import { sameObservation } from '../../domain/reports/identity';
import type { SimulationState } from '../simulation/useSimulation';
import type { TrialRecovery } from '../simulation/useTrialRecovery';
import { SourceView } from '../../components/ui/SourceView';

export function FailureReport({
  run,
  recovery,
  canRetry,
  onReveal,
  busy,
  onBusy,
}: {
  run: SimulationState;
  recovery: TrialRecovery;
  canRetry: boolean;
  onReveal: () => void;
  busy: boolean;
  onBusy: (busy: boolean) => void;
}) {
  const failure = run.failedTrial!;
  const e = failure.execution;
  const { check, diagnostic, checking, passed, retry, editing } = recovery;
  const seed = e.report.seed;
  const status = useRef<HTMLElement>(null);
  const [showSource, setShowSource] = useState(false);
  const hasSnapshot = !editing || recovery.execution?.source !== e.source;
  const failed = check?.execution ?? e;
  const message = diagnosticMessage(
    failed.diagnostic?.message ??
      failed.report.halt_diagnostic ??
      (check?.execution ? null : run.failure),
  );
  useEffect(() => {
    if (
      check &&
      !checking &&
      (!diagnostic || check.error) &&
      document.activeElement?.id !== 'script-input'
    )
      status.current?.scrollIntoView({ block: 'center', behavior: 'instant' });
  }, [check, checking, diagnostic]);
  const [error, setError] = useState('');
  async function saveFailure() {
    onBusy(true);
    setError('');
    try {
      const bundle = await run.controller().execute('EXPORT_SOURCE_REPORT', {
        compiled: failure.compiled,
        seed: e.report.seed,
      });
      if (!sameObservation(bundle.report.execution, e))
        throw new Error(tr('Failure report differs from the recorded execution.'));
      downloadFile('nte-failure-' + e.report.seed + '.json', bundle.report_json);
    } catch (cause) {
      setError(
        tr('Could not save the failure report for seed {0}. {1}', seed, errorMessage(cause)),
      );
    } finally {
      onBusy(false);
    }
  }
  return (
    <section
      ref={status}
      className="trial-status"
      data-passed={passed}
      aria-label={tr('Failed trial report')}
    >
      <div className="trial-tools">
        <strong id="run-status" role="status">
          {passed
            ? tr('Seed {0} passed', seed)
            : tr('Failed seed') + ' ' + seed + ' ' + tr('· excluded from statistics')}
          {!passed &&
            run.result &&
            ' · ' + tr('{0} / {1} iterations', run.result.aggregate.completed, run.result.trials)}
        </strong>
        {diagnostic && (
          <button className="text-button" onClick={onReveal}>
            {tr('Go to error on line')} {diagnostic.loc.line}
          </button>
        )}
        {hasSnapshot && (
          <button aria-expanded={showSource} onClick={() => setShowSource(!showSource)}>
            {check ? tr('Original failure') : tr('Executed source')}
          </button>
        )}
        <button disabled={busy} onClick={() => void saveFailure()}>
          {tr('Download failure report')}
        </button>
        {editing && (
          <button disabled={busy || !canRetry} onClick={() => void retry()}>
            {tr('Retry seed {0}', seed)}
          </button>
        )}
      </div>
      {checking || passed || check?.error ? (
        <div className="trial-outcome" role="status">
          {checking
            ? tr('Checking seed {0}…', seed)
            : passed
              ? tr('Only this seed was checked. Run the full simulation to update results.')
              : tr('Could not check seed {0}. {1}', seed, check?.error)}
        </div>
      ) : (
        <p className="trial-message" role="status">
          {message}
        </p>
      )}
      {showSource && hasSnapshot && (
        <>
          {check && (
            <p>
              {tr('Original failure')} ·{' '}
              {diagnosticMessage(e.diagnostic?.message ?? e.report.halt_diagnostic ?? run.failure)}
            </p>
          )}
          <SourceView execution={e} event={null} />
        </>
      )}
      {error && <p role="alert">{error}</p>}
    </section>
  );
}
