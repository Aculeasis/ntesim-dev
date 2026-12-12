import { Worker as NodeWorker } from 'node:worker_threads';

export function installControlledTrialWorker() {
  const delivery = {};
  globalThis.Worker = class {
    pending = new Map();
    constructor(script) {
      this.worker = new NodeWorker(new URL('../node_worker_bridge.mjs', import.meta.url), {
        workerData: { script: String(script) },
      });
      this.worker.on('message', (data) => {
        const deliver = (reply = data) => this.onmessage?.({ data: reply });
        const intercept = this.pending.get(data.id);
        if (!intercept || data.type === 'PROGRESS') return deliver();
        this.pending.delete(data.id);
        intercept(data, deliver);
      });
      this.worker.on('error', (error) => this.onerror?.(error));
    }
    postMessage(message, transfer) {
      const intercept = delivery.onRequest?.(message);
      if (intercept) this.pending.set(message.id, intercept);
      this.worker.postMessage(message, transfer);
    }
    terminate() {
      return this.worker.terminate();
    }
  };
  return delivery;
}
