import { useEffect, useRef, useState } from 'react';
import {
  SimulationController,
  SimulationCancelledError,
  SourceTrialError,
} from '../../infrastructure/worker/controller';
import type { FailedSourceTrial } from '../../domain/contracts/source';
import type { ImportedReportBundle } from '../../infrastructure/storage/files';
import { trialSetup, type TrialResult } from '../../domain/contracts/trials';
import { errorMessage } from '../../components/ui/format';
export type RunStatus = 'idle' | 'running' | 'completed' | 'partial' | 'stopped' | 'failed';

export function restoredStatus({ failure, cancelled, result }: ImportedReportBundle): RunStatus {
  if (failure) return 'failed';
  if (cancelled) return 'stopped';
  return result.partial ? 'partial' : 'completed';
}

export function resumablePrefix(status: RunStatus, result: TrialResult | null) {
  return status === 'stopped' && result?.partial && result.samples.length > 0 ? result : null;
}

const initialRun = {
  status: 'idle' as RunStatus,
  source: '',
  runName: null as string | null,
  runId: 0,
  result: null as TrialResult | null,
  progress: 0,
  stage: '',
  failure: null as string | null,
  failedTrial: null as FailedSourceTrial | null,
};

function mergeResult(old: TrialResult | null, next: TrialResult) {
  return old ? { ...next, ...trialSetup(old) } : next;
}

export function useSimulation() {
  const client = useRef<SimulationController | null>(null);
  const [state, setState] = useState(initialRun);
  const { status, result, source } = state;
  const busy = useRef(false);
  const controller = () => (client.current ??= new SimulationController());
  useEffect(
    () => () => {
      client.current?.cancel();
      client.current?.terminateWorker();
    },
    [],
  );
  const run = async (
    source: string,
    workers: number,
    name: string | null,
    retained?: TrialResult,
  ) => {
    if (busy.current) return null;
    busy.current = true;
    let latest = retained ?? null;
    setState((old) => ({
      ...initialRun,
      source,
      runName: name,
      runId: retained ? old.runId : old.runId + 1,
      result: retained ?? null,
      progress: retained ? Math.floor((100 * retained.samples.length) / retained.trials) : 0,
      status: 'running',
      stage: retained
        ? 'Verifying retained trials in a fresh Worker'
        : 'Loading WebAssembly engine',
    }));
    try {
      const runner = controller();
      // Imported prefixes can follow a completed run with its Worker still alive.
      if (retained) runner.terminateWorker();
      else runner.setWorkerCount(workers);
      const final = await runner.execute(
        'SIMULATE_NTE',
        { source, resume: retained },
        {
          onUpdate: (next) => {
            const snapshot = mergeResult(latest, next);
            latest = snapshot;
            setState((old) => ({ ...old, result: snapshot }));
          },
          onProgress: (pct, stage) => {
            setState((old) => ({ ...old, progress: pct, stage }));
          },
        },
      );
      const result = mergeResult(latest, final);
      const outcome = { result, status: 'completed' as const, failure: null, failedTrial: null };
      setState((old) => ({ ...old, ...outcome, stage: '' }));
      return outcome;
    } catch (error) {
      const message = error instanceof Error && error.message ? error.message : errorMessage(error),
        cancelled = error instanceof SimulationCancelledError;
      // The last UPDATE can reach Studio before Stop cancels the pending SUCCESS.
      const completed = cancelled && latest && !latest.partial;
      const status: RunStatus = completed ? 'completed' : cancelled ? 'stopped' : 'failed';
      const outcome = {
        result: latest,
        status,
        failedTrial: error instanceof SourceTrialError ? error.failure : null,
        failure: cancelled ? null : message,
      };
      setState((old) => ({
        ...old,
        ...outcome,
        progress: completed ? 100 : old.progress,
        stage: '',
      }));
      return outcome;
    } finally {
      busy.current = false;
    }
  };
  const loadReport = (bundle: ImportedReportBundle) => {
    // A Worker can already be active before React renders the busy state.
    if (busy.current || client.current?.isBusy) return false;
    const { source, result, failure, failedTrial } = bundle;
    const status = restoredStatus(bundle);
    setState((old) => ({
      source,
      result,
      runName: null,
      failure,
      failedTrial,
      status,
      stage: '',
      runId: old.runId + 1,
      progress: Math.floor((100 * result.aggregate.completed) / result.trials),
    }));
    return true;
  };
  return {
    ...state,
    run,
    loadReport,
    resume: () => {
      const prefix = resumablePrefix(status, result);
      if (prefix) return run(source, 0, state.runName, prefix);
    },
    cancel: () => client.current?.cancel(),
    controller,
  };
}
export type SimulationState = ReturnType<typeof useSimulation>;
