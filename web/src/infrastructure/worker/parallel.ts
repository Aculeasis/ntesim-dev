import type { CompiledSourceProgram } from '../../domain/contracts/script';
import type { TrialSample, TrialAggregate } from '../../domain/contracts/trials';
import type { SourceExecution } from '../../domain/contracts/source';
import type { RunCallbacks } from './protocol';
import { PIPELINE_DEPTH, MIN_FLUSH_INTERVAL, type WorkerPool } from './pool';
import {
  PROGRESS_INTERVAL_MS,
  chooseChunkCount,
  prepareParallelSource,
  type ChunkResult,
  validateChunk,
} from './parallel_schedule';
import { SourceTrialError } from './controller';
import { cancelParallelRequests, sendWorkerRequest } from './parallel_transport';
import { assembleTrialResult, nextFlushInterval, formatChunkFailure } from './trial_result';

let nextRunKeyId = 1;

function takePrefix(
  ready: Map<number, ChunkResult>,
  offset: number,
  compiled: CompiledSourceProgram,
) {
  // Keep offset zero separate so the first update always contains one trial.
  const batch: ChunkResult[] = [];
  let nextCommitted = offset;
  let failure: SourceTrialError | undefined;
  do {
    const chunk = ready.get(nextCommitted);
    if (!chunk) break;
    ready.delete(nextCommitted);
    batch.push(chunk);
    nextCommitted += chunk.samples.length;
    if (chunk.failure) {
      failure = new SourceTrialError(formatChunkFailure(nextCommitted, chunk.failure), {
        compiled,
        execution: chunk.failure,
      });
    }
  } while (offset > 0 && !failure);

  return { batch, nextCommitted, failure };
}

export async function executeParallelNte(options: {
  payload: { source: string };
  callbacks: RunCallbacks;
  pool: WorkerPool;
  wasmSource: BufferSource | string;
  isCurrent: () => boolean;
  signal: AbortSignal;
  resolve: (value: unknown) => void;
  reject: (error: unknown) => void;
}) {
  const {
    payload,
    callbacks,
    pool,
    wasmSource,
    isCurrent,
    signal,
    resolve,
    reject: fail,
  } = options;
  const started = performance.now();

  const workers = pool.ensure(pool.count).slice(0, pool.count);
  const capacityWaiters: (() => void)[] = [];
  const releaseCapacity = () => {
    for (const resume of capacityWaiters.splice(0)) resume();
  };
  const isAlive = () => isCurrent() && !signal.aborted;
  signal.addEventListener(
    'abort',
    () => {
      releaseCapacity();
      cancelParallelRequests(workers);
    },
    { once: true },
  );

  const prepared = await prepareParallelSource({
    worker: workers[0],
    source: payload.source,
    wasmSource,
    callbacks,
    isAlive,
  });
  if (!prepared || !isAlive()) return;
  const { compiled, party } = prepared;
  const totalTrials: number = compiled.trials;
  callbacks.onProgress?.(10, `Simulating across ${workers.length} workers...`);

  const runKey = `source-run-${nextRunKeyId++}`;
  const cachedWorkers = new WeakSet<object>();
  const capacity = PIPELINE_DEPTH * workers.length;
  let nextDispatchOffset = 0;
  let tailChunk: number | undefined;
  let uncommitted = 0;
  let failureQueued = false;
  let emaMsPerTrial: number | null = null;

  let first: SourceExecution | null = null;
  let computedCount = 0;
  const ready = new Map<number, ChunkResult>();
  const allSamples: TrialSample[] = [];
  let lastUpdate = started;
  let lastProgress: number | undefined;
  let flushInterval = MIN_FLUSH_INTERVAL;
  let lastSnapshot: TrialAggregate | undefined;
  let pendingCommit: Promise<void> | undefined;

  const drainCompleted = async () => {
    while (isAlive() && ready.has(allSamples.length)) {
      const { batch, nextCommitted, failure } = takePrefix(ready, allSamples.length, compiled);

      // A failure can end an empty block after earlier, unflushed successes.
      // Snapshot that prefix once, unless it has already been published.
      if (failure && nextCommitted === (lastSnapshot?.completed ?? 0)) throw failure;
      const now = performance.now();
      const isLast = nextCommitted === totalTrials;
      const isDue =
        allSamples.length === 0 || isLast || !!failure || now - lastUpdate >= flushInterval;
      const elapsed = now - started;
      const flushStart = performance.now();

      const aggResponses = await Promise.all(
        batch.map((chunk, idx) => {
          const obsBin = chunk.observations_bin;
          const transfer = obsBin instanceof Uint8Array ? [obsBin.buffer] : undefined;
          return sendWorkerRequest<TrialAggregate | null>(
            workers[0],
            {
              type: 'ADD_SOURCE_OBSERVATIONS',
              payload: {
                ...(obsBin instanceof Uint8Array
                  ? { observations_bin: obsBin }
                  : { observations: chunk.observations }),
                elapsed_ms: elapsed,
                snapshot: isDue && idx === batch.length - 1,
              },
            },
            wasmSource,
            transfer,
          );
        }),
      );
      if (!isAlive()) return;
      if (isDue) {
        const snapshot = aggResponses.at(-1);
        if (snapshot?.completed !== nextCommitted)
          throw new Error('Trial aggregate count mismatch');
        lastSnapshot = snapshot;
      }
      first ??= batch[0].first_execution ?? null;
      for (const chunk of batch) allSamples.push(...chunk.samples);
      uncommitted -= batch.length;
      releaseCapacity();

      if (first && !isLast && isDue && lastSnapshot) {
        const resultSnapshot = assembleTrialResult({
          party,
          compiled,
          execution: first,
          aggregate: lastSnapshot,
          samples: allSamples.slice(),
        });
        callbacks.onUpdate?.(resultSnapshot);
        if (!isAlive()) return;
        flushInterval = nextFlushInterval(performance.now() - flushStart);
        lastUpdate = performance.now();
      }
      if (failure) throw failure;
    }
  };

  const commitCompleted = () => {
    if (pendingCommit || !isAlive() || !ready.has(allSamples.length)) return;
    pendingCommit = drainCompleted()
      .catch(fail)
      .finally(() => {
        pendingCommit = undefined;
        commitCompleted();
      });
  };

  const reportProgress = (res: ChunkResult) => {
    computedCount += res.samples.length;
    const now = performance.now();
    if (
      computedCount < totalTrials &&
      (lastProgress === undefined ||
        res.first_execution ||
        now - lastProgress >= PROGRESS_INTERVAL_MS)
    ) {
      lastProgress = now;
      callbacks.onProgress?.(
        Math.min(99, Math.floor((100 * computedCount) / totalTrials)),
        `Running ${computedCount} / ${totalTrials}`,
      );
    }
  };

  const dispatchNext = async (workerIdx: number) => {
    while (isAlive() && !failureQueued && nextDispatchOffset < totalTrials) {
      if (uncommitted >= capacity) {
        await new Promise<void>((resume) => capacityWaiters.push(resume));
        continue;
      }
      const offset = nextDispatchOffset;
      const remaining = totalTrials - offset;
      const count = tailChunk
        ? Math.min(tailChunk, remaining)
        : chooseChunkCount(offset, remaining, workers.length, emaMsPerTrial);
      // Divide the last wave once. Repeating the division on each dispatch
      // produces a geometric series of tiny chunks and repeated setup work.
      if (count * workers.length >= remaining) tailChunk = count;
      nextDispatchOffset += count;
      uncommitted++;
      const worker = workers[workerIdx];
      const hasCachedProgram = cachedWorkers.has(worker);
      const chunkStarted = performance.now();
      try {
        const chunk = await sendWorkerRequest<Omit<ChunkResult, 'samples'>>(
          worker,
          {
            type: 'RUN_SOURCE_CHUNK',
            payload: {
              ...(hasCachedProgram ? {} : { compiled }),
              program_key: runKey,
              start_offset: offset,
              count,
            },
          },
          wasmSource,
        );

        if (!isAlive()) return;
        if (!hasCachedProgram) {
          cachedWorkers.add(worker);
        }

        const res = validateChunk(chunk, offset, count, compiled.request.seed);
        if (offset > 0 && hasCachedProgram && res.samples.length > 0 && !res.failure) {
          const perTrial = (performance.now() - chunkStarted) / res.samples.length;
          emaMsPerTrial = emaMsPerTrial === null ? perTrial : emaMsPerTrial * 0.6 + perTrial * 0.4;
        }

        if (res.failure) {
          failureQueued = true;
          releaseCapacity();
        } else {
          reportProgress(res);
        }
        if (!isAlive()) return;
        ready.set(offset, res);
        commitCompleted();
      } catch (err) {
        fail(err);
        return;
      }
    }
  };

  const workerPromises: Promise<void>[] = [];
  // The primary has already prepared the source. It can compute the first
  // report immediately and run compact chunks between ordered commits.
  for (let i = 0; i < workers.length; i++) {
    workerPromises.push(dispatchNext(i));
  }

  await Promise.all(workerPromises);
  while (pendingCommit) await pendingCommit;

  if (!isAlive()) return;

  if (allSamples.length !== totalTrials || !first || !lastSnapshot) {
    throw new Error(`Incomplete trials: ${allSamples.length} / ${totalTrials}`);
  }

  const finalResult = assembleTrialResult({
    party,
    compiled,
    execution: first,
    samples: allSamples,
    aggregate: lastSnapshot,
  });
  callbacks.onProgress?.(100, `Completed ${totalTrials} / ${totalTrials}`);
  if (!isAlive()) return;
  callbacks.onUpdate?.(finalResult);
  if (isAlive()) resolve(finalResult);
}
