import type { TrialSample } from '../../domain/contracts/trials';
import type { SourceExecution } from '../../domain/contracts/source';
import { decodeObservationSamples } from '../wasm/observation-samples';
import { FLUSH_COST_RATIO, MAX_FLUSH_INTERVAL, MIN_FLUSH_INTERVAL } from './pool';
import { throwDiagnostics } from '../wasm/script';
import { sendWorkerRequest } from './parallel_transport';
import type { RunCallbacks, WorkerTransport } from './protocol';

export const MAX_CHUNK_SIZE = 50;
export const TARGET_CHUNK_MS = 200;
export const PROGRESS_INTERVAL_MS = 60;

export interface ChunkResult {
  first_execution?: SourceExecution | null;
  failure?: SourceExecution | null;
  samples: TrialSample[];
  observations?: { sample: TrialSample }[];
  observations_bin?: Uint8Array;
}

function matchesSeed(execution: SourceExecution, seed: number) {
  return execution.request?.seed === seed && execution.report?.seed === seed;
}

export function validateChunk(
  chunk: Omit<ChunkResult, 'samples'>,
  offset: number,
  count: number,
  initialSeed: number,
): ChunkResult {
  const samples =
    chunk.observations_bin instanceof Uint8Array
      ? decodeObservationSamples(chunk.observations_bin)
      : chunk.observations?.map((row) => row.sample);
  const seed = initialSeed + offset;
  const { first_execution, failure } = chunk;
  if (
    !samples ||
    (failure ? samples.length >= count : samples.length !== count) ||
    samples.some((sample, index) => sample?.seed !== seed + index) ||
    Boolean(first_execution) !== (offset === 0 && !failure) ||
    (first_execution && !matchesSeed(first_execution, seed)) ||
    (failure && !matchesSeed(failure, seed + samples.length))
  ) {
    throw new Error('Worker returned an invalid trial chunk');
  }
  return { ...chunk, samples };
}

export function chooseChunkCount(
  offset: number,
  remaining: number,
  computeWorkerCount: number,
  emaMsPerTrial: number | null,
): number {
  if (offset === 0 || emaMsPerTrial === null) return 1;
  const byBudget = Math.max(
    1,
    Math.min(MAX_CHUNK_SIZE, Math.round(TARGET_CHUNK_MS / Math.max(emaMsPerTrial, 0.1))),
  );
  const tailCap = Math.max(1, Math.ceil(remaining / (2 * computeWorkerCount)));
  return Math.min(byBudget, tailCap, remaining);
}

export function nextFlushInterval(flushCost: number): number {
  return Math.min(Math.max(flushCost * FLUSH_COST_RATIO, MIN_FLUSH_INTERVAL), MAX_FLUSH_INTERVAL);
}

export function formatChunkFailure(failedOffset: number, failure: SourceExecution): string {
  const diagnostic = failure.diagnostic;
  return `${diagnostic ? `Line ${diagnostic.loc.line}, column ${diagnostic.loc.column}: ` : ''}Trial ${failedOffset + 1} halted: ${diagnostic?.message ?? failure.report?.halt_diagnostic ?? 'execution is not eligible'}`;
}

export async function prepareParallelSource(options: {
  worker: WorkerTransport;
  source: string;
  wasmSource: BufferSource | string;
  callbacks: RunCallbacks;
  isAlive: () => boolean;
}): Promise<{ compiled: any; party: any } | null> {
  const { worker, source, wasmSource, callbacks, isAlive } = options;
  callbacks.onProgress?.(5, 'Compiling source scenario');
  if (!isAlive()) return null;
  const compileRaw: any = await sendWorkerRequest(
    worker,
    {
      type: 'INVOKE',
      payload: { action: 'compile_source', payload: { source } },
    },
    wasmSource,
  );
  if (!isAlive()) return null;
  const compileRes = compileRaw?.data ?? compileRaw;
  const { compiled, party, diagnostics } = compileRes ?? {};
  if (diagnostics && diagnostics.length > 0) {
    throwDiagnostics(diagnostics);
  }
  if (!compiled || !party) {
    throw new Error('Missing live source compilation or party.');
  }
  callbacks.onProgress?.(10, 'Initializing aggregator');
  if (!isAlive()) return null;
  await sendWorkerRequest(
    worker,
    {
      type: 'INVOKE',
      payload: { action: 'start_source_trials', payload: compiled },
    },
    wasmSource,
  );
  if (!isAlive()) return null;
  return { compiled, party };
}
