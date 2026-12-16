import { wasmBytes as bytes } from './fixtures/wasm.ts';
import assert from 'node:assert/strict';
import { SimulationController } from '../src/infrastructure/worker/controller.ts';
import { installControlledTrialWorker } from './fixtures/controlled_trial_worker.mjs';
import { engine } from './native-compiler.ts';

const source = `options stop=victory iteration=7 seed=42 crit=random;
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
    // Use the identical source on the other scheduling path, including workers=1.
    controller.setWorkerCount(count === 1 ? 4 : 1);
    const reference = await controller.execute('SIMULATE_NTE', { source: configuredSource });
    assert.deepEqual(result.report, reference.report);
    assert.deepEqual(result.aggregate.metrics, reference.aggregate.metrics);
    assert.equal(result.partial, false);
  }
} finally {
  controller.terminateWorker();
  delete globalThis.Worker;
}
