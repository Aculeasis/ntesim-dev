import assert from 'node:assert/strict';
import { Worker } from 'node:worker_threads';
import { wasmBytes } from './wasm.ts';

// Exercise the real protocol directly. Controller scheduling has a separate fixture.
export function openWorker(timeoutMs = 60000) {
  const worker = new Worker(new URL('../node_worker_bridge.mjs', import.meta.url), {
    workerData: {
      script: new URL('../../src/infrastructure/worker/worker.ts', import.meta.url).href,
    },
  });
  let id = 0;
  function request(type, payload) {
    const requestId = ++id;
    return new Promise((resolve, reject) => {
      const timeout = setTimeout(() => failure(new Error(`${type} response timeout`)), timeoutMs);
      function cleanup() {
        clearTimeout(timeout);
        worker.off('message', receive);
        worker.off('error', failure);
      }
      function failure(error) {
        cleanup();
        reject(error);
      }
      function receive(message) {
        if (message.id !== requestId || !['SUCCESS', 'ERROR'].includes(message.type)) return;
        cleanup();
        resolve(message);
      }
      worker.on('message', receive);
      worker.once('error', failure);
      worker.postMessage({ id: requestId, type, payload, wasmSource: wasmBytes });
    });
  }
  async function success(type, payload) {
    const message = await request(type, payload);
    assert.equal(message.type, 'SUCCESS', message.error);
    return message.result;
  }
  return { request, success, terminate: () => worker.terminate() };
}
