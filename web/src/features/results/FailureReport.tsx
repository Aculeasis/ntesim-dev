import { tr } from '../../domain/locale';
import { useState } from 'react';
import { downloadFile } from '../../infrastructure/storage/files';
import { errorMessage } from '../../components/ui/format';
import { sameObservation } from '../../domain/reports/identity';
import type { FailedSourceTrial } from '../../domain/contracts/source';
import type { SimulationController } from '../../infrastructure/worker/controller';
import { SourceView } from '../../components/ui/SourceView';

export function FailureReport({
  failure,
  controller,
  busy,
  onBusy,
}: {
  failure: FailedSourceTrial;
  controller: () => SimulationController;
  busy: boolean;
  onBusy: (busy: boolean) => void;
}) {
  const e = failure.execution;
  const [error, setError] = useState('');
  async function saveFailure() {
    onBusy(true);
    setError('');
    try {
      const bundle = await controller().execute('EXPORT_SOURCE_REPORT', {
        compiled: failure.compiled,
        seed: e.report.seed,
      });
      if (!sameObservation(bundle.report.execution, e))
        throw new Error(tr('Failure report differs from the recorded execution.'));
      downloadFile('nte-failure-' + e.report.seed + '.json', bundle.report_json);
    } catch (cause) {
      setError(errorMessage(cause));
    } finally {
      onBusy(false);
    }
  }
  return (
    <section className="panel" aria-label={tr('Failed trial report')}>
      <h2>
        {tr('Failed seed') + ' '}
        {e.report.seed}
        {' ' + tr('· excluded from statistics')}
      </h2>
      <p>
        {e.diagnostic?.code} · {e.diagnostic?.message ?? e.report.halt_diagnostic}
      </p>
      <SourceView execution={e} event={null} />
      <button disabled={busy} onClick={() => void saveFailure()}>
        {tr('Download failure report')}
      </button>
      {error && <p role="alert">{error}</p>}
    </section>
  );
}
