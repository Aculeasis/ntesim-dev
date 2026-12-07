import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { SimulationController } from '../src/infrastructure/worker/controller.ts';
import { installControlledTrialWorker } from './fixtures/controlled_trial_worker.mjs';
import { engine } from './native-compiler.ts';

const bytes = readFileSync(
  new URL('../../target/wasm-bindgen/ntesim_wasm_bg.wasm', import.meta.url),
);
const source = `options duration=10 iteration=7 seed=42 crit=random;
mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
target hp=100000000 def=0 resist%=0; active mint;
mint attack; wait(1);`;

installControlledTrialWorker();
const controller = new SimulationController({ wasmSource: bytes, workerCount: 4 });
try {
  const baseline = await controller.execute('SIMULATE_NTE', { source });
  for (const [option, count] of [
    ['workers=1', 1],
    ['workers=0', 4],
    ['workers=2', 2],
    ['', 4],
  ]) {
    const configuredSource = option
      ? source.replace('crit=random;', `crit=random ${option};`)
      : source;
    const { options } = engine.compileSource(configuredSource);
    controller.setWorkerCount(options.workers ?? 0);
    const stages = [];
    const result = await controller.execute(
      'SIMULATE_NTE',
      { source: configuredSource },
      { onProgress: (_progress, stage) => stages.push(stage) },
    );
    assert.equal(controller.workerCount, count);
    assert.equal(controller.pool.ensure(1).length, count);
    assert.ok(
      stages.includes(count === 1 ? 'Running 1 / 7' : `Simulating across ${count} workers...`),
    );
    assert.deepEqual(result.samples, baseline.samples);
    controller.setWorkerCount(1);
    const sequential =
      count === 1 ? result : await controller.execute('SIMULATE_NTE', { source: configuredSource });
    assert.deepEqual(result.report, sequential.report);
    assert.deepEqual(result.aggregate.metrics, sequential.aggregate.metrics);
    assert.equal(result.partial, false);
  }
} finally {
  controller.terminateWorker();
  delete globalThis.Worker;
}
