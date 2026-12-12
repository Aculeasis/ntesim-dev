import type { ScenarioProgramRequest, ScenarioRequest } from '../../domain/contracts/scenario';
import type { ScenarioReport } from '../../domain/contracts/report';
import type {
  FailedSourceTrial,
  SourceExecution,
  SourceSampleRequest,
} from '../../domain/contracts/source';
import type { TrialResult } from '../../domain/contracts/trials';
import type {
  ComparisonBundle,
  ExperimentRequest,
  ReportBundle,
  ReportRequest,
  SourceReplayVerification,
} from '../../domain/contracts/source-report';
import type {
  RunCallbacks,
  RunTask,
  WorkerTransport,
  WorkerRequest,
  WorkerResponse,
  WorkerCommand,
} from './protocol';
import { WorkerPool, defaultWorkerCount } from './pool';
import { executeParallelNte } from './parallel';
export class SourceTrialError extends Error {
  constructor(
    message: string,
    readonly failure: FailedSourceTrial,
  ) {
    super(message);
  }
}
export class SimulationCancelledError extends Error {}
export class SimulationController {
  pool: WorkerPool;
  worker: WorkerTransport | null = null;
  currentTaskId = 0;
  activeTask: RunTask | null = null;
  get isBusy(): boolean {
    return this.activeTask !== null && this.worker !== null;
  }
  wasmSource: BufferSource | string;
  timeoutMs: number;
  constructor(
    options: {
      wasmSource?: BufferSource | string;
      timeoutMs?: number;
      workerCount?: number;
      workerFactory?: () => WorkerTransport;
    } = {},
  ) {
    this.wasmSource =
      options.wasmSource ??
      new URL('../../../../target/wasm-bindgen/ntesim_wasm_bg.wasm', import.meta.url).href;
    this.timeoutMs = options.timeoutMs ?? 0;
    // Vite bundles the TypeScript entry when the URL is inside the Worker constructor.
    const createWorker =
      options.workerFactory ??
      (() => new Worker(new URL('./worker.ts', import.meta.url), { type: 'module' }));
    this.pool = new WorkerPool(createWorker, options.workerCount);
  }
  get workerCount(): number {
    return this.pool.count;
  }
  setWorkerCount(count: number): void {
    this.pool.setWorkerCount(count);
  }
  initWorker() {
    if (!this.worker) {
      const worker = this.pool.primary();
      this.worker = worker;
      worker.onmessage = (event) => {
        if (this.worker === worker) this.handleMessage(event);
      };
      worker.onerror = (event) => {
        if (this.worker === worker) this.handleWorkerError(event);
      };
    }
    return this.worker;
  }
  terminateWorker() {
    this.pool.terminate();
    this.worker = null;
  }
  private beginTask(
    id: number,
    callbacks: RunCallbacks,
    resolve: RunTask['resolve'],
    reject: RunTask['reject'],
  ) {
    const timer =
      this.timeoutMs > 0
        ? setTimeout(
            () => this.cancel('Execution timed out after ' + this.timeoutMs / 1000 + 's'),
            this.timeoutMs,
          )
        : null;
    const lifecycle = new AbortController();
    const finish = () => {
      if (timer) clearTimeout(timer);
      this.activeTask = null;
      lifecycle.abort();
    };
    const task: RunTask = {
      id,
      resolve: (value) => {
        finish();
        resolve(value);
      },
      reject: (error) => {
        finish();
        reject(error);
      },
      onProgress: callbacks.onProgress ?? (() => {}),
      onUpdate: callbacks.onUpdate ?? (() => {}),
      samples: [],
    };
    this.activeTask = task;
    return { task, signal: lifecycle.signal };
  }

  private fail(task: RunTask, error: unknown) {
    if (this.activeTask !== task) return;
    this.terminateWorker();
    task.reject(error instanceof Error ? error : new Error(String(error)));
  }

  execute(
    type: 'SIMULATE_NTE',
    payload: { source: string; resume?: TrialResult },
    callbacks?: RunCallbacks,
  ): Promise<TrialResult>;
  execute(
    type: 'SOURCE_SAMPLE',
    payload: SourceSampleRequest,
    callbacks?: RunCallbacks,
  ): Promise<SourceExecution>;
  execute(
    type: 'SIMULATE_GAME',
    payload: ScenarioRequest | ScenarioProgramRequest,
    callbacks?: RunCallbacks,
  ): Promise<ScenarioReport>;
  execute(type: 'EXPORT_SOURCE_REPORT', payload: ReportRequest): Promise<ReportBundle>;
  execute(
    type: 'REPLAY_SOURCE_REPORT',
    payload: { report_json: string },
  ): Promise<SourceReplayVerification>;
  execute(
    type: 'COMPARE_SOURCE_REPORTS',
    payload: { baseline: string; candidate: string; request: ExperimentRequest },
  ): Promise<ComparisonBundle>;
  execute(
    type: WorkerCommand['type'],
    payload: unknown,
    callbacks?: RunCallbacks,
  ): Promise<unknown>;
  execute(
    type: WorkerCommand['type'],
    payload: unknown,
    callbacks: RunCallbacks = {},
  ): Promise<unknown> {
    if (this.isBusy)
      return Promise.reject(
        new Error(
          'Simulation runner is currently busy. Cancel existing task before starting a new one.',
        ),
      );
    try {
      this.initWorker();
    } catch (error) {
      return Promise.reject(error);
    }
    const id = ++this.currentTaskId;
    return new Promise((resolve, reject) => {
      const { task, signal } = this.beginTask(id, callbacks, resolve, reject);
      if (
        type === 'SIMULATE_NTE' &&
        this.pool.count > 1 &&
        !(payload as { resume?: unknown })?.resume
      ) {
        const fail = (error: unknown) => this.fail(task, error);
        void executeParallelNte({
          payload: payload as { source: string },
          callbacks,
          pool: this.pool,
          wasmSource: this.wasmSource,
          isCurrent: () => this.activeTask?.id === id,
          signal,
          resolve: task.resolve,
          reject: fail,
        }).catch(fail);
        return;
      }
      try {
        this.worker!.postMessage({
          id,
          type,
          payload,
          wasmSource: this.wasmSource,
        } as WorkerRequest);
      } catch (error) {
        this.fail(task, error);
      }
    });
  }

  cancel(reason = 'Simulation cancelled by user') {
    const task = this.activeTask;
    if (!task) return;
    try {
      this.pool.broadcast({ id: task.id, type: 'CANCEL' });
    } catch {
      /* Termination still cancels a broken transport. */
    } finally {
      this.terminateWorker();
      task.reject(
        reason === 'Simulation cancelled by user'
          ? new SimulationCancelledError(reason)
          : new Error(reason),
      );
    }
  }
  handleMessage(event: MessageEvent<WorkerResponse>) {
    const message = event.data,
      task = this.activeTask;
    if (!task || task.id !== message.id) return;
    try {
      switch (message.type) {
        case 'PROGRESS':
          task.onProgress(message.progress, message.stage);
          break;
        case 'UPDATE': {
          const { samples_delta, sample_offset, ...snapshot } = message.result;
          if (sample_offset !== task.samples.length)
            throw new Error('Trial update sample offset mismatch');
          task.samples = task.samples.concat(samples_delta);
          task.onUpdate({ ...snapshot, samples: task.samples });
          break;
        }
        case 'SUCCESS':
          task.resolve(message.result);
          break;
        case 'ERROR':
          this.terminateWorker();
          task.reject(
            message.source_failure
              ? new SourceTrialError(message.error, message.source_failure)
              : new Error(message.error || 'Unknown simulation error'),
          );
          break;
        case 'CANCELLED':
          this.terminateWorker();
          task.reject(new SimulationCancelledError('Simulation cancelled'));
          break;
      }
    } catch (error) {
      this.terminateWorker();
      task.reject(
        new Error(
          `Report update failed: ${error instanceof Error ? error.message : String(error)}`,
        ),
      );
    }
  }
  handleWorkerError(event: ErrorEvent) {
    this.activeTask?.reject(new Error(`Worker fatal error: ${event.message || 'Worker crash'}`));
    this.terminateWorker();
  }
}
