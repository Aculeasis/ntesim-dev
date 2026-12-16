import { wasmBytes } from './fixtures/wasm.ts';
import assert from 'node:assert/strict';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { SamplePage } from '../src/features/playback/SamplePage.tsx';
import { SimulationController, SourceTrialError } from '../src/infrastructure/worker/controller.ts';
import {
  installControlledTrialWorker,
  trialSource,
  failOnCrit,
} from './fixtures/controlled_trial_worker.mjs';
import { importReportFile, serializeReportBundle } from '../src/infrastructure/storage/files.ts';

async function workerReports() {
  const source = trialSource(3, 'mint attack; wait(1);');
  const previous = globalThis.Worker;
  installControlledTrialWorker();
  const controller = new SimulationController({
    wasmSource: wasmBytes,
    workerCount: 2,
    timeoutMs: 30000,
  });
  async function failureOf(source) {
    const updates = [];
    try {
      await controller.execute('SIMULATE_NTE', { source }, { onUpdate: (r) => updates.push(r) });
    } catch (error) {
      assert.ok(error instanceof SourceTrialError);
      return {
        source,
        status: 'failed',
        failure: error.message,
        failedTrial: error.failure,
        result: updates.at(-1),
        first: updates[0],
      };
    }
    assert.fail('Expected a failed trial');
  }
  try {
    const result = await controller.execute('SIMULATE_NTE', { source });
    assert.deepEqual(
      result.samples.map((s) => s.seed),
      [42, 43, 44],
    );
    const completed = { source, result, status: 'completed', failure: null, failedTrial: null };
    const foreign = await failureOf(trialSource(3, 'mint burst; wait(1);'));
    const failed = await failureOf(failOnCrit(trialSource(12)));
    const pending = await failureOf(failOnCrit(trialSource(12), 'wait_for_energy(100)'));
    for (const trial of [failed, pending]) {
      assert.equal(trial.result.aggregate.completed, 9);
      assert.equal(trial.failedTrial.execution.report.seed, 51);
    }
    return { completed, foreign, failed, pending };
  } finally {
    controller.terminateWorker();
    if (previous === undefined) delete globalThis.Worker;
    else globalThis.Worker = previous;
  }
}

export async function checkTrialIdentity(engine) {
  const { completed, foreign, failed, pending } = await workerReports();
  const read = (bundle) =>
    importReportFile(new File([JSON.stringify(bundle)], 'trials.json'), engine);
  async function rejectEdits(bundle, edits) {
    for (const edit of edits) {
      const bad = structuredClone(bundle);
      edit(bad);
      await assert.rejects(read(bad), /simulation report data/i, String(edit));
    }
  }
  const success = JSON.parse(serializeReportBundle(completed));
  await rejectEdits(success, [
    (v) => (v.samples[2].seed = v.samples[1].seed),
    (v) => (v.samples[1].seed = 800),
    (v) => v.samples.reverse(),
    (v) => ([v.samples[1], v.samples[2]] = [v.samples[2], v.samples[1]]),
    (v) => (v.samples[2].seed = 45),
    (v) => (v.samples[2].seed = '044'),
    (v) => v.request.seed++,
    (v) => v.compiled.request.seed++,
    (v) => v.compiled.trials++,
    (v) => (v.failed_trial = foreign.failedTrial),
  ]);

  function setExecutionSeed({ request, report }, seed) {
    request.seed = seed;
    request.source_replay_binding.replay_seed = seed;
    report.seed = seed;
    report.rng.seed = seed;
  }
  // Exercise the portable wire range independently of the live Studio input limit.
  const wide = structuredClone(success);
  const start = 1n << 53n;
  setExecutionSeed(wide, String(start));
  wide.compiled.request.seed = String(start);
  wide.samples.forEach((s, i) => (s.seed = String(start + BigInt(i))));
  const imported = (await read(wide)).result;
  assert.deepEqual(imported.samples, wide.samples);
  const replay = renderToStaticMarkup(
    createElement(SamplePage, { result: imported, visible: true }),
  );
  assert.match(replay, /id="sample-seed"[^>]*disabled/);
  assert.match(replay, /id="load-sample"[^>]*disabled/);
  assert.ok(replay.includes(`Replay for seed ${start}`));
  await rejectEdits(wide, [
    (v) => (v.samples[1].seed = v.samples[0].seed),
    (v) => (v.samples[2].seed = '18446744073709551616'),
  ]);

  const failure = JSON.parse(serializeReportBundle(failed));
  const successfulTrial = engine.runSourceSample({ compiled: failure.compiled, seed: 52 });
  assert.equal(successfulTrial.report.execution_completed, true);
  await rejectEdits(failure, [
    (v) => (v.failed_trial.execution = successfulTrial),
    (v) => (v.failure = null),
    (v) => (v.failure = '   '),
    (v) => (v.cancelled = true),
    (v) => (v.failed_trial = foreign.failedTrial),
    (v) => (v.failed_trial.execution.source += ' '),
    (v) => delete v.failed_trial.execution.diagnostic.loc,
    (v) => (v.failed_trial.execution.diagnostic.loc.offset = v.source.length + 1),
    (v) => (v.failed_trial.compiled.input.source += ' '),
    (v) => v.failed_trial.compiled.trials++,
    (v) => (v.failed_trial.compiled.engine_version += 'x'),
    (v) => (v.failed_trial.execution.report.engine_source_sha256 = '0'.repeat(64)),
    (v) => (v.failed_trial.execution.report.engine_version += 'x'),
    (v) => (v.failed_trial.execution.request.source_replay_binding.program_sha256 = '0'.repeat(64)),
    (v) => (v.failed_trial.execution.report.combat_setup_sha256 = '0'.repeat(64)),
    (v) => (v.failed_trial.execution.request.content_id += 'x'),
    (v) => v.failed_trial.execution.request.seed++,
    (v) => v.failed_trial.execution.report.seed++,
    (v) => v.failed_trial.execution.request.source_replay_binding.replay_seed++,
    (v) => (v.failed_trial.execution.report.execution_completed = true),
    (v) => (v.failed_trial.execution.report.success = true),
    (v) => (v.failed_trial.execution.report.status = 'ok'),
    (v) => (v.failed_trial.execution.report.game_dps_computed = true),
    ...[41, 50, 54].map((seed) => (v) => setExecutionSeed(v.failed_trial.execution, seed)),
  ]);

  // Import checks the stored build, independently of the installed engine.
  const historical = structuredClone(failure);
  for (const artifact of [
    historical.compiled,
    historical.report,
    historical.failed_trial.compiled,
    historical.failed_trial.execution.report,
  ]) {
    artifact.engine_version = '0.0.1';
    artifact.engine_source_sha256 = 'a'.repeat(64);
  }
  assert.deepEqual((await read(historical)).failedTrial, historical.failed_trial);

  return { completed, failed, pending };
}
