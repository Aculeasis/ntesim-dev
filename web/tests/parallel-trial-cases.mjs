import { failOnCrit, trialSource } from './fixtures/controlled_trial_worker.mjs';
import {
  decodeObservationSamples,
  MAX_CHUNK_SIZE,
  MAX_STEP_SIZE,
} from '../src/infrastructure/wasm/observation-samples.ts';
import assert from 'node:assert/strict';
import { importReportFile, serializeReportBundle } from '../src/infrastructure/storage/files.ts';
import { mock } from 'node:test';
import { resumablePrefix } from '../src/features/simulation/useSimulation.ts';
import { validateChunk } from '../src/infrastructure/worker/parallel_schedule.ts';
import { SourceTrialError } from '../src/infrastructure/worker/controller.ts';

export function withoutTiming({
  aggregate: { elapsed_ms, trials_per_second, ...aggregate },
  ...result
}) {
  return { ...result, aggregate };
}

export function checkChunkRanges(samples) {
  // The JSON fallback and the binary transport share the same range checks.
  const observations = samples.slice(1, 3).map((sample) => ({ sample }));
  assert.deepEqual(validateChunk({ observations }, 1, 2, 42).samples, samples.slice(1, 3));
  for (const [offset, count, rows] of [
    [2, 2, observations],
    [1, 3, observations],
    [1, 2, [observations[0], observations[0]]],
  ]) {
    assert.throws(
      () => validateChunk({ observations: rows }, offset, count, 42),
      /invalid trial chunk/,
    );
  }
}

export function checkObservationTransport(engine, compiled, first, summary) {
  // These requests fit the compiled interval, so only the transport limits apply.
  engine.startSourceTrials(compiled);
  assert.throws(() => engine.stepSourceTrials(0, MAX_STEP_SIZE + 1), /invalid source trial/);
  assert.deepEqual(
    engine.stepSourceTrials(0, MAX_STEP_SIZE).samples_delta,
    summary.samples.slice(0, 25),
  );
  assert.throws(
    () => engine.runSourceChunkBin({ compiled, start_offset: 0, count: MAX_CHUNK_SIZE + 1 }),
    /invalid source chunk/,
  );

  // Read the same prefix as the coordinator and deliver the opaque body to Rust.
  engine.startSourceTrials(compiled);
  for (const [start_offset, count, snapshot] of [
    [0, MAX_CHUNK_SIZE, false],
    [50, 1, true],
  ]) {
    const chunk = engine.runSourceChunkBin({ compiled, start_offset, count });
    assert.deepEqual(chunk.first_execution, start_offset === 0 ? first : null);
    assert.equal(chunk.failure, null);
    assert.deepEqual(
      decodeObservationSamples(chunk.observations_bin),
      summary.samples.slice(start_offset, start_offset + count),
    );
    // The previous format lacks exact actor totals in CRIT slots.
    const previous = chunk.observations_bin.slice();
    previous.set(new TextEncoder().encode('NTEOBS6\0'));
    assert.throws(() => decodeObservationSamples(previous), /header/);
    assert.throws(() => engine.addSourceObservationsBin(previous, 0, snapshot), /header/);
    // Both readers must reject reserved bits before the valid chunk is committed.
    const corrupt = chunk.observations_bin.slice();
    const firstDpsFlags = 8 + 4 + 8 + 8; // magic, count, seed, damage
    corrupt[firstDpsFlags] |= 0x04;
    assert.throws(() => decodeObservationSamples(corrupt), /time basis/);
    assert.throws(() => engine.addSourceObservationsBin(corrupt, 0, snapshot), /time basis/);
    assert.deepEqual(
      engine.addSourceObservationsBin(chunk.observations_bin, 0, snapshot),
      snapshot ? summary.aggregate : null,
    );
  }
}

export function checkCritTransport(engine) {
  function compare(source) {
    const { compiled } = engine.compileSource(source);
    const input = { compiled, start_offset: 0, count: compiled.trials };
    const reports = Array.from(
      { length: compiled.trials },
      (_, i) => engine.runSourceSample({ compiled, seed: 42 + i }).report,
    );
    const chunk = engine.invoke('run_source_chunk', input).data;
    engine.startSourceTrials(compiled);
    const json = engine.invoke('add_source_observations', {
      observations: chunk.observations,
      elapsed_ms: 0,
      snapshot: true,
    }).data;
    const direct = engine.invoke('aggregate_trials', {
      request: compiled.request,
      total: compiled.trials,
      reports,
      elapsed_ms: 0,
    }).data.aggregate;
    engine.startSourceTrials(compiled);
    const binary = engine.runSourceChunkBin(input);
    assert.deepEqual(engine.addSourceObservationsBin(binary.observations_bin, 0, true), direct);
    assert.deepEqual(json, direct);
    return { first: reports[0], stats: direct.actors[0].crit_overcap };
  }

  const wide = compare(`options duration=3 strict=false iteration=3 seed=42;
    mint char lvl=80/80 awakening=0 talent=1;
    mint add stats cr%=1.05 atk=4000000000000000;
    target hp=9007199254740991 def=0 resist%=0; active mint; mint skill; wait(3);`);
  assert.equal(wide.first.crit_overcap[0].over_damage, '10800000000001610');
  assert.equal(wide.stats.damage_share, 1);

  const fixedTicks = compare(`options duration=20 strict=false iteration=3 seed=42;
    baicang char lvl=80/80 awakening=0 talent=1 start_energy=120;
    baicang add stats cr%=1.05;
    target hp=100000000 def=0 resist%=0; target hp=100000000 def=0 resist%=0;
    active baicang; baicang burst; wait(20);`);
  assert.equal(fixedTicks.stats.eligible_hits, 6);
  assert.equal(fixedTicks.stats.over_hits, 6);
  assert.ok(fixedTicks.stats.damage_share > 0 && fixedTicks.stats.damage_share < 1);

  const mixed = compare(`options duration=20 strict=false iteration=20 seed=42;
    zero char lvl=80/80 awakening=[3] talent=1 start_energy=100; zero add stats cr%=0.8;
    target hp=100000000 def=0 resist%=0; active zero; zero burst; wait(4); zero attack; wait(20);`);
  assert.equal(mixed.stats.eligible_hits, 160);
  assert.equal(mixed.stats.over_hits, 140);
  assert.ok(mixed.stats.damage_share > 0 && mixed.stats.damage_share < 1);
}

export async function stopWithGap(controller, delivery, source) {
  // Delay offsets 1 and 2, then release seed 45 after a full flush interval.
  const firstPublished = Promise.withResolvers();
  const later = Promise.withResolvers();
  const gapUpdates = [];
  let lateCommit;
  let now = 0;
  const clock = mock.method(performance, 'now', () => now);
  delivery.onRequest = ({ type, payload }) => {
    if (type === 'RUN_SOURCE_CHUNK' && payload.start_offset === 0) {
      return (_, deliver) => {
        now = 25;
        deliver();
      };
    }
    if (type === 'RUN_SOURCE_CHUNK' && payload.start_offset > 0) {
      return (_, deliver) => {
        if (payload.start_offset === 3) later.resolve(deliver);
      };
    }
    if (type === 'ADD_SOURCE_OBSERVATIONS' && gapUpdates.length) {
      lateCommit = Promise.withResolvers();
      return (_, deliver) => {
        deliver();
        lateCommit.resolve();
      };
    }
  };
  const gap = controller.execute(
    'SIMULATE_NTE',
    { source },
    {
      onUpdate(update) {
        gapUpdates.push(update);
        firstPublished.resolve();
      },
    },
  );
  const cancelled = assert.rejects(gap, /cancelled/);
  try {
    await Promise.race([firstPublished.promise, gap]);
    const release = await Promise.race([later.promise, gap]);
    now += 1001;
    release();
    await new Promise(setImmediate);
    // If the scheduler sent the out-of-order block, let its snapshot arrive.
    if (lateCommit) {
      await Promise.race([lateCommit.promise, gap]);
      await new Promise(setImmediate);
    }
  } finally {
    controller.cancel();
    clock.mock.restore();
    delivery.onRequest = undefined;
  }
  await cancelled;
  assert.deepEqual(
    gapUpdates.map((r) => r.samples.map((s) => s.seed)),
    [[42]],
  );
  assert.equal(lateCommit, undefined);
  const prefix = gapUpdates.at(-1);
  assert.equal(controller.isBusy, false);
  assert.equal(resumablePrefix('stopped', prefix), prefix);
  return prefix;
}

export async function checkOrderedFailures(
  controller,
  delivery,
  source,
  failedSource,
  sequential,
  summarize,
) {
  const firstFailure = Promise.withResolvers();
  const laterFailure = Promise.withResolvers();
  delivery.onRequest = ({ type, payload }) => {
    if (type !== 'RUN_SOURCE_CHUNK') return;
    if (payload.start_offset === 0) return (_, deliver) => firstFailure.resolve(deliver);
    return (_, deliver) => {
      deliver();
      laterFailure.resolve();
    };
  };
  const failedUpdates = [];
  const reordered = controller.execute(
    'SIMULATE_NTE',
    { source: failedSource },
    { onUpdate: (r) => failedUpdates.push(r) },
  );
  try {
    await Promise.race([laterFailure.promise, reordered]);
    const release = await Promise.race([firstFailure.promise, reordered]);
    release();
    await assert.rejects(reordered, (error) => {
      assert.ok(error instanceof SourceTrialError);
      assert.match(error.message, /Line 4, column 6: Trial 1 halted/);
      assert.equal(error.failure.execution.report.execution_completed, false);
      assert.equal(error.failure.execution.diagnostic.code, 'admission');
      assert.equal(error.failure.execution.request.seed, 42);
      return true;
    });
    assert.deepEqual(failedUpdates, []);
  } finally {
    delivery.onRequest = undefined;
  }

  // Random crits at 51 and 58 trigger an unaffordable burst inside two different chunks.
  const conditional = failOnCrit(source);
  const barriers = new Map([0, 1, 2, 3, 4, 12].map((offset) => [offset, Promise.withResolvers()]));
  const sent = [];
  const frozen = mock.method(performance, 'now', () => 0);
  delivery.onRequest = ({ type, payload }) => {
    if (type !== 'RUN_SOURCE_CHUNK') return;
    sent.push(payload.start_offset);
    return (reply, deliver) => barriers.get(payload.start_offset)?.resolve({ reply, deliver });
  };
  const failing = controller.execute(
    'SIMULATE_NTE',
    { source: conditional },
    { onUpdate: (r) => failedUpdates.push(r) },
  );
  try {
    for (const offset of [2, 0, 12, 4, 3, 1]) {
      const { reply, deliver } = await Promise.race([barriers.get(offset).promise, failing]);
      if (offset === 12 || offset === 4) {
        const failedSeed = offset === 12 ? 58 : 51;
        assert.equal(reply.result.failure.request.seed, failedSeed);
        const invalid = structuredClone(reply.result);
        invalid.failure.report.seed++;
        assert.throws(() => validateChunk(invalid, offset, 8, 42), /invalid trial chunk/);
      }
      deliver();
    }
    await assert.rejects(failing, (error) => {
      assert.ok(error instanceof SourceTrialError);
      assert.match(error.message, /Trial 10 halted/);
      assert.equal(error.failure.execution.report.seed, 51);
      return true;
    });
    assert.deepEqual(sent, [0, 1, 2, 3, 4, 12]);
    assert.deepEqual(
      failedUpdates.map((r) => r.samples.length),
      [1, 9],
    );
    const retained = failedUpdates.at(-1);
    assert.deepEqual(retained.samples, sequential.samples.slice(0, 9));
    assert.equal(retained.partial, true);
    assert.equal(resumablePrefix('failed', retained), null);
    assert.deepEqual(retained.aggregate, summarize(9, 0).aggregate);
  } finally {
    frozen.mock.restore();
    delivery.onRequest = undefined;
  }
}

export async function checkBufferedCancellation(controller, delivery, source, sequential) {
  // Eight outstanding chunks fill the four compute Workers' pipeline, even
  // while a hole or an unacknowledged aggregation prevents publication.
  for (const mode of ['held-first', 'cancel', 'transport']) {
    const full = Promise.withResolvers();
    const acknowledgement = Promise.withResolvers();
    const missing = Promise.withResolvers();
    let dispatched = 0,
      computed = 0;
    const callbacks = [];
    delivery.onRequest = ({ type, payload }) => {
      if (type === 'ADD_SOURCE_OBSERVATIONS')
        return (_, deliver) => acknowledgement.resolve(deliver);
      if (type !== 'RUN_SOURCE_CHUNK') return;
      dispatched++;
      if (payload.start_offset === (mode === 'held-first' ? 0 : 1))
        return (reply, deliver) => missing.resolve({ reply, deliver });
      return (_, deliver) => {
        deliver();
        if (++computed === 7) full.resolve();
      };
    };
    const blocked = controller.execute(
      'SIMULATE_NTE',
      { source: trialSource(401) },
      {
        onProgress: (_, stage) => callbacks.push(stage),
        onUpdate: () => callbacks.push('update'),
      },
    );
    const oldWorker = controller.worker;
    await Promise.race([full.promise, blocked]);
    const { reply, deliver } = await Promise.race([missing.promise, blocked]);
    const acknowledge =
      mode !== 'held-first' && (await Promise.race([acknowledgement.promise, blocked]));
    await new Promise(setImmediate);
    assert.equal(dispatched, 8);
    assert.ok(callbacks.some((stage) => stage.startsWith('Running ')));
    assert.ok(!callbacks.includes('update'));
    const before = callbacks.slice();
    if (mode === 'transport') deliver({ id: reply.id, type: 'ERROR', error: 'broken transport' });
    else controller.cancel();
    await assert.rejects(blocked, mode === 'transport' ? /broken transport/ : /cancelled/);
    assert.equal(controller.isBusy, false);
    delivery.onRequest = undefined;
    const replacement = controller.execute('SIMULATE_NTE', { source });
    assert.notEqual(controller.worker, oldWorker);
    deliver();
    if (acknowledge) acknowledge();
    oldWorker.onerror({ message: 'obsolete crash' });
    assert.deepEqual(withoutTiming(await replacement), withoutTiming(sequential));
    assert.deepEqual(callbacks, before);
  }
}

export async function checkInstantReport(controller, engine) {
  const source = `options stop=victory iteration=51 seed=42 crit=fixed;
    lacrimosa char lvl=80/80 awakening=0 talent=8;
    target hp=1 def=0 resist%=0; active lacrimosa; lacrimosa skill;`;
  const result = await controller.execute('SIMULATE_NTE', { source });
  assert.equal(result.report.absolute_elapsed_us, 0);
  assert.ok(result.report.total_damage_dealt > 0);
  assert.equal(result.samples.length, 51);
  for (const sample of result.samples) {
    assert.equal(sample.damage, result.report.total_damage_dealt);
    for (const metric of ['dps', 'eps', 'granted_eps', 'hps', 'shp']) {
      assert.deepEqual(sample[metric], { relative: null, absolute: null });
    }
  }
  assert.deepEqual(result.aggregate.timeline, []);
  const text = serializeReportBundle(
    { source, result, status: 'complete', failure: null, failedTrial: null },
    true,
  );
  const restored = await importReportFile(new File([text], 'instant.json'), engine);
  assert.deepEqual(restored.result.samples, result.samples);
  assert.deepEqual(restored.result.aggregate, result.aggregate);
}

export async function checkSharedSwitchReport(controller, engine, source) {
  // The Worker aggregates binary chunks. Compare with the JSON report path,
  // then restore the delivered means and the underlying damage shares.
  const script = engine.editOptions(source, { iteration: 2 });
  const result = await controller.execute('SIMULATE_NTE', { source: script });
  const json = engine.invoke('aggregate_trials', {
    request: result.compiled.request,
    total: 2,
    reports: [42, 43].map(
      (seed) => engine.runSourceSample({ compiled: result.compiled, seed }).report,
    ),
    elapsed_ms: 0,
  }).data;
  const text = serializeReportBundle(
    { source: script, result, status: 'complete', failure: null, failedTrial: null },
    true,
  );
  const restored = await importReportFile(new File([text], 'shared-switch.json'), engine);
  const expected = json.aggregate.actors[3];
  assert.equal(expected.actions.qte.mean, 11);
  assert.equal(expected.actions.invoke.mean, 3);
  assert.ok(expected.action_damage.qte > 0 && expected.action_damage.invoke > 0);
  for (const run of [result, restored.result]) {
    const actor = run.aggregate.actors[3];
    assert.deepEqual(actor.actions, expected.actions);
    assert.deepEqual(actor.action_damage, expected.action_damage);
    assert.equal(actor.damage.mean, expected.damage.mean);
  }
}
