import { useEffect, useRef, useState } from 'react';
import { errorMessage } from '../components/ui/format';
import { comparisonSummary, mismatch } from '../domain/reports/comparison';
import type { NtesimWasm } from '../infrastructure/wasm/client';
import { loadEngine } from '../infrastructure/wasm/load';
import {
  SimulationCancelledError,
  SimulationController,
} from '../infrastructure/worker/controller';

export async function compareScripts(
  engine: NtesimWasm,
  runner: SimulationController,
  baseline: string,
  candidates: string[],
  progress: (script: number) => void,
) {
  async function measure(source: string) {
    const result = await runner.execute('SIMULATE_NTE', { source });
    const context = engine.invoke<string>('studio_comparison_context', result.compiled).data;
    const summary = comparisonSummary(result, context);
    const metrics = {
      meanDamage: result.aggregate.metrics.damage.mean,
      relativeDps: summary.dps,
      absoluteDps: result.aggregate.metrics.dps.absolute?.mean ?? null,
      warnings: result.aggregate.rotation_warnings,
    };
    return { summary, metrics };
  }

  progress(1);
  const base = await measure(baseline);
  const seed = Number(base.summary.first),
    trials = base.summary.count;
  const rows = [];
  for (const [index, candidate] of candidates.entries()) {
    progress(index + 2);
    try {
      const source = engine.editOptions(candidate, { seed, iteration: trials });
      const { summary, metrics } = await measure(source);
      const error = mismatch(base.summary, summary);
      rows.push(
        error
          ? { index, error }
          : {
              index,
              ...metrics,
              relativeDpsDelta: summary.dps - base.summary.dps,
            },
      );
    } catch (error) {
      if (error instanceof SimulationCancelledError) throw error;
      rows.push({ index, error: errorMessage(error) });
    }
  }
  return { seed, trials, baseline: base.metrics, candidates: rows };
}

export function useSiteComparison() {
  const active = useRef<SimulationController | null>(null);
  const [progress, setProgress] = useState<{ script: number; total: number }>();
  const cancel = () => active.current?.cancel();
  useEffect(() => cancel, []);
  async function compare(baseline: string, candidates: string[]) {
    if (active.current) return { error: 'A comparison is already running.' };
    const runner = new SimulationController({ workerCount: 1 });
    active.current = runner;
    try {
      const engine = await loadEngine();
      return await compareScripts(engine, runner, baseline, candidates, (script) =>
        setProgress({ script, total: candidates.length + 1 }),
      );
    } catch (error) {
      if (error instanceof SimulationCancelledError) return { cancelled: true };
      return { error: 'Baseline failed. ' + errorMessage(error) };
    } finally {
      runner.terminateWorker();
      active.current = null;
      setProgress(undefined);
    }
  }
  return { compare, progress, cancel };
}
