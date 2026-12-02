import type { RunCallbacks } from './protocol';
import { PIPELINE_DEPTH, MIN_FLUSH_INTERVAL, type WorkerPool } from './pool';
import {
  PROGRESS_INTERVAL_MS,
  chooseChunkCount,
  formatChunkFailure,
  nextFlushInterval,
  prepareParallelSource,
  type ChunkResult,
  type ReadyChunk,
} from './parallel_schedule';
import { SourceTrialError } from './controller';
import { cancelParallelRequests, sendWorkerRequest } from './parallel_transport';

let nextRunKeyId = 1;

export async function executeParallelNte(options: {
  payload: { source: string };
  callbacks: RunCallbacks;
  pool: WorkerPool;
  wasmSource: BufferSource | string;
  isCurrent: () => boolean;
  signal: AbortSignal;
  finish: () => void;
  resolve: (value: unknown) => void;
  reject: (error: Error) => void;
}) {
  const { payload, callbacks, pool, wasmSource, isCurrent, signal, finish, resolve, reject } =
    options;
  const started = performance.now();

  const workers = pool.ensure(pool.count).slice(0, pool.count);
  let cancelled = false;
  const capacityWaiters: (() => void)[] = [];
  const releaseCapacity = () => {
    for (const resume of capacityWaiters.splice(0)) resume();
  };
  const isAlive = () => isCurrent() && !cancelled;
  const fail = (error: unknown) => {
    if (!isAlive()) return;
    finish();
    reject(error instanceof Error ? error : new Error(String(error)));
  };
  signal.addEventListener(
    'abort',
    () => {
      cancelled = true;
      releaseCapacity();
      cancelParallelRequests(workers);
    },
    { once: true },
  );

  let prepared: { compiled: any; party: any } | null;
  try {
    prepared = await prepareParallelSource({
      worker: workers[0],
      source: payload.source,
      wasmSource,
      callbacks,
      isAlive,
    });
  } catch (err) {
    fail(err);
    return;
  }
  if (!prepared || !isAlive()) return;
  const { compiled, party } = prepared;
  const totalTrials: number = compiled.trials;
  callbacks.onProgress?.(10, `Simulating across ${workers.length} workers...`);

  const runKey = `source-run-${nextRunKeyId++}`;
  const cachedWorkers = new WeakSet<object>();
  const computeWorkersStart = workers.length > 1 ? 1 : 0;
  const computeWorkerCount = workers.length - computeWorkersStart;
  const capacity = PIPELINE_DEPTH * computeWorkerCount;
  let nextDispatchOffset = 0;
  let uncommitted = 0;
  let failureQueued = false;
  let emaMsPerTrial: number | null = null;

  let first: any = null;
  let publishedFirst = false;
  let committedCount = 0;
  let computedCount = 0;
  const readyQueue: ReadyChunk[] = [];
  const allSamples: any[] = [];
  let lastUpdate = started;
  let lastProgress = started;
  let reportedProgress = false;
  let flushInterval = MIN_FLUSH_INTERVAL;
  let lastSnapshot: any = null;
  let pendingCommit: Promise<void> | undefined;

  const drainCompleted = async () => {
    while (isAlive() && readyQueue.length > 0) {
      const failedItem = readyQueue.find((item) => item.res.failure);
      if (failedItem) {
        readyQueue.length = 0;
        const { offset, res: ready } = failedItem;
        fail(
          new SourceTrialError(formatChunkFailure(offset, ready), {
            compiled,
            execution: ready.failure,
          }),
        );
        return;
      }

      let batch: ReadyChunk[];
      if (!publishedFirst) {
        const firstIdx = readyQueue.findIndex((item) => item.offset === 0);
        if (firstIdx === -1) return;
        batch = readyQueue.splice(firstIdx, 1);
      } else {
        batch = readyQueue.splice(0, readyQueue.length);
      }

      const now = performance.now();
      const batchSamples = batch.reduce((sum, item) => sum + item.res.samples.length, 0);
      const nextCommitted = committedCount + batchSamples;
      const isLast = nextCommitted === totalTrials;
      const needFirstPublish = first !== null && !publishedFirst;
      const isDue = needFirstPublish || isLast || now - lastUpdate >= flushInterval;
      const elapsed = now - started;
      const flushStart = performance.now();

      const aggResponses = await Promise.all(
        batch.map(({ res: ready }, idx) => {
          const obsBin = ready.observations_bin;
          const transfer = obsBin instanceof Uint8Array ? [obsBin.buffer] : undefined;
          return sendWorkerRequest<any>(
            workers[0],
            {
              type: 'ADD_SOURCE_OBSERVATIONS',
              payload: {
                ...(obsBin instanceof Uint8Array
                  ? { observations_bin: obsBin }
                  : { observations: ready.observations }),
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
      committedCount = nextCommitted;
      for (const { res: ready } of batch) {
        allSamples.push(...ready.samples);
      }
      uncommitted -= batch.length;
      releaseCapacity();
      const lastAgg = aggResponses[aggResponses.length - 1];
      const aggSnapshot = lastAgg?.data ?? lastAgg;
      if (aggSnapshot) lastSnapshot = aggSnapshot;

      if (first && !isLast && isDue && lastSnapshot) {
        publishedFirst = true;
        const resultSnapshot = {
          party,
          compiled,
          request: first.request,
          report: first.report,
          actionLocations: first.action_locations,
          occurrences: first.occurrences,
          trials: totalTrials,
          aggregate: lastSnapshot,
          warnings: [],
          partial: true,
          samples: allSamples.slice(),
        };
        callbacks.onUpdate?.(resultSnapshot);
        if (!isAlive()) return;
        flushInterval = nextFlushInterval(performance.now() - flushStart);
        lastUpdate = performance.now();
      }
    }
  };

  const commitCompleted = () => {
    const canDrain = publishedFirst
      ? readyQueue.length > 0
      : readyQueue.some((item) => item.offset === 0 || item.res.failure);
    if (pendingCommit || !isAlive() || !canDrain) return;
    pendingCommit = drainCompleted()
      .catch(fail)
      .finally(() => {
        pendingCommit = undefined;
        commitCompleted();
      });
  };

  const dispatchNext = async (workerIdx: number) => {
    while (isAlive() && !failureQueued && nextDispatchOffset < totalTrials) {
      if (uncommitted >= capacity) {
        await new Promise<void>((resume) => capacityWaiters.push(resume));
        continue;
      }
      const offset = nextDispatchOffset;
      const count = chooseChunkCount(
        offset,
        totalTrials - offset,
        computeWorkerCount,
        emaMsPerTrial,
      );
      nextDispatchOffset += count;
      uncommitted++;
      const worker = workers[workerIdx];
      const hasCachedProgram = cachedWorkers.has(worker);
      const chunkStarted = performance.now();
      try {
        const res = await sendWorkerRequest<ChunkResult>(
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

        const validObs =
          res.observations_bin instanceof Uint8Array
            ? res.observations_bin.byteLength >= 16
            : Array.isArray(res.observations) && res.observations.length === res.samples.length;
        if (
          !validObs ||
          (res.failure ? res.samples.length >= count : res.samples.length !== count)
        ) {
          throw new Error('Worker returned an invalid trial chunk');
        }

        if (offset > 0 && res.samples.length > 0 && !res.failure) {
          const perTrial = (performance.now() - chunkStarted) / res.samples.length;
          emaMsPerTrial = emaMsPerTrial === null ? perTrial : emaMsPerTrial * 0.6 + perTrial * 0.4;
        }

        if (res.first_execution) {
          first = res.first_execution;
        }

        if (res.failure) {
          failureQueued = true;
          releaseCapacity();
        } else {
          computedCount += res.samples.length;
          const now = performance.now();
          if (
            computedCount < totalTrials &&
            (!reportedProgress || res.first_execution || now - lastProgress >= PROGRESS_INTERVAL_MS)
          ) {
            reportedProgress = true;
            lastProgress = now;
            callbacks.onProgress?.(
              Math.min(99, Math.floor((100 * computedCount) / totalTrials)),
              `Running ${computedCount} / ${totalTrials}`,
            );
          }
        }
        readyQueue.push({ offset, res });
        commitCompleted();
      } catch (err) {
        fail(err);
        return;
      }
    }
  };

  const workerPromises: Promise<void>[] = [];
  // Reserve worker 0 for commits/aggregation when the pool has compute workers.
  for (let i = computeWorkersStart; i < workers.length; i++) {
    workerPromises.push(dispatchNext(i));
  }

  await Promise.all(workerPromises);
  while (pendingCommit) await pendingCommit;

  if (!isAlive()) return;

  if (committedCount < totalTrials) {
    fail(new Error(`Incomplete trials: ${committedCount} / ${totalTrials}`));
    return;
  }

  allSamples.sort((a, b) => a.seed - b.seed);

  const elapsed = performance.now() - started;
  let finalAggregate = lastSnapshot;
  if (!finalAggregate) {
    try {
      const finalRaw: any = await sendWorkerRequest(
        workers[0],
        {
          type: 'INVOKE',
          payload: { action: 'snapshot_source_trials', payload: elapsed },
        },
        wasmSource,
      );
      finalAggregate = finalRaw?.data ?? finalRaw;
    } catch (err) {
      fail(err);
      return;
    }
  }
  if (!isAlive()) return;

  const finalResult = {
    party,
    compiled,
    request: first.request,
    report: first.report,
    actionLocations: first.action_locations,
    occurrences: first.occurrences,
    samples: allSamples,
    trials: totalTrials,
    aggregate: finalAggregate,
    warnings: [],
    partial: false,
  };
  finish();
  callbacks.onProgress?.(100, `Completed ${totalTrials} / ${totalTrials}`);
  callbacks.onUpdate?.(finalResult);
  resolve(finalResult);
}
