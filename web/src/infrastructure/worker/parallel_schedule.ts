import { msg } from '../../domain/locale';
import type { TrialSample } from '../../domain/contracts/trials';
import type { SourceExecution } from '../../domain/contracts/source';
import { decodeObservationSamples, MAX_CHUNK_SIZE } from '../wasm/observation-samples';
import { throwDiagnostics } from '../wasm/script';
import { sendWorkerRequest } from './parallel_transport';
import type { RunCallbacks, WorkerTransport } from './protocol';

import type {
  SourceChunkMetadata,
  WasmInvokeSuccessResponse,
} from '../../../../crates/wasm/js/ntesim.js';
import type {
  SourceCompileResponse,
  CompiledSourceProgram,
  PartyInspection,
} from '../../domain/contracts/script';

export const TARGET_CHUNK_MS = 200;
export const PROGRESS_INTERVAL_MS = 60;

export interface ChunkResult extends SourceChunkMetadata<SourceExecution> {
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
  // Measure compact chunks after each Worker has loaded the program.
  // Reserve one seed per Worker first, including the detailed sample.
  if (offset < computeWorkerCount) return 1;
  if (emaMsPerTrial === null) return Math.min(8, Math.ceil(remaining / computeWorkerCount));
  const byBudget = Math.max(
    1,
    Math.min(MAX_CHUNK_SIZE, Math.round(TARGET_CHUNK_MS / Math.max(emaMsPerTrial, 0.1))),
  );
  const tailCap = Math.max(1, Math.ceil(remaining / computeWorkerCount));
  return Math.min(byBudget, tailCap, remaining);
}

export async function prepareParallelSource(options: {
  worker: WorkerTransport;
  source: string;
  wasmSource: BufferSource | string;
  callbacks: RunCallbacks;
  isAlive: () => boolean;
}): Promise<{ compiled: CompiledSourceProgram; party: PartyInspection } | null> {
  const { worker, source, wasmSource, callbacks, isAlive } = options;
  callbacks.onProgress?.(5, msg('Compiling source scenario'));
  if (!isAlive()) return null;
  const compileRaw = await sendWorkerRequest<WasmInvokeSuccessResponse<SourceCompileResponse>>(
    worker,
    {
      type: 'INVOKE',
      payload: { action: 'compile_source', payload: { source } },
    },
    wasmSource,
  );
  if (!isAlive()) return null;
  const { compiled, party, diagnostics } = compileRaw.data;
  if (diagnostics && diagnostics.length > 0) {
    throwDiagnostics(diagnostics);
  }
  if (!compiled || !party) {
    throw new Error('Missing live source compilation or party.');
  }
  callbacks.onProgress?.(10, msg('Initializing aggregator'));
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
