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
      const intercept = delivery.onRequest?.(message, this);
      if (intercept) this.pending.set(message.id, intercept);
      this.worker.postMessage(message, transfer);
    }
    terminate() {
      return this.worker.terminate();
    }
  };
  return delivery;
}

export function trialSource(iterations, rotation = 'while .time < 3 { mint attack; wait(1); }') {
  return `options stop=victory iteration=${iterations} seed=42 crit=random;
mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=0;
target hp=100000000 def=0 resist%=0; active mint;
${rotation}`;
}

// Seed 51 is the first crit that crosses this threshold.
export function failOnCrit(source, action = 'mint burst') {
  return `${source}\nif .target.hp < 99999680 { ${action}; }`;
}
