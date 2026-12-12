import assert from 'node:assert/strict';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { Worker } from 'node:worker_threads';
import { NtesimWasm } from '../src/infrastructure/wasm/client.ts';
import { parseLosslessJson } from '../src/infrastructure/storage/lossless-json.ts';

export async function gameParityFixture(output) {
  const root = new URL('../../', import.meta.url);
  mkdirSync(output, { recursive: true });
  const bytes = readFileSync(new URL('target/wasm-bindgen/ntesim_wasm_bg.wasm', root));
  const wasm = await NtesimWasm.create(bytes);
  const native = (request, name) => {
    const path = new URL(`${name}.json`, output);
    writeFileSync(path, JSON.stringify(request));
    const cli = fileURLToPath(
      new URL(`target/debug/ntesim${process.platform === 'win32' ? '.exe' : ''}`, root),
    );
    const report = parseLosslessJson(
      execFileSync(cli, ['run-game', fileURLToPath(path)], { encoding: 'utf8' }),
    );
    const { audit, input_hashes, request_sha256, ...gameplay } = report;
    return gameplay;
  };
  async function assertWorker(request, report) {
    const worker = new Worker(new URL('./node_worker_bridge.mjs', import.meta.url), {
      workerData: {
        script: new URL('../src/infrastructure/worker/worker.ts', import.meta.url).href,
      },
    });
    try {
      const workerReport = new Promise((resolve, reject) => {
        worker.on('error', reject);
        worker.on('message', (message) => {
          if (message.type === 'SUCCESS') resolve(message.result);
          if (message.type === 'ERROR') reject(new Error(message.error));
        });
      });
      worker.postMessage({ id: 1, type: 'SIMULATE_GAME', wasmSource: bytes, payload: request });
      assert.deepEqual(await workerReport, report);
    } finally {
      await worker.terminate();
    }
  }
  return { native, bytes, wasm, assertWorker };
}
