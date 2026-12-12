import { engine as wasm } from './native-compiler.ts';
import { wasmBytes as bytes } from './fixtures/wasm.ts';
import { nativeJson } from './fixtures/native.ts';
import { openWorker } from './fixtures/worker.mjs';
import assert from 'node:assert/strict';
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

export function gameParityFixture(output) {
  mkdirSync(output, { recursive: true });
  const native = (request, name) => {
    const path = new URL(`${name}.json`, output);
    writeFileSync(path, JSON.stringify(request));
    const report = nativeJson(['run-game', fileURLToPath(path)]);
    const { audit, input_hashes, request_sha256, ...gameplay } = report;
    return gameplay;
  };
  async function assertWorker(request, report) {
    const worker = openWorker();
    try {
      assert.deepEqual(await worker.success('SIMULATE_GAME', request), report);
    } finally {
      await worker.terminate();
    }
  }
  return { native, bytes, wasm, assertWorker };
}
