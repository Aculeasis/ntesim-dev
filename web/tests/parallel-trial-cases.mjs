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
  const barriers = new Map([0, 1, 2, 3, 11].map((offset) => [offset, Promise.withResolvers()]));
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
    for (const offset of [2, 0, 11, 3, 1]) {
      const { reply, deliver } = await Promise.race([barriers.get(offset).promise, failing]);
      if (offset === 11 || offset === 3) {
        const failedSeed = offset === 11 ? 58 : 51;
        assert.equal(reply.result.failure.request.seed, failedSeed);
        const invalid = structuredClone(reply.result);
        invalid.failure.report.seed++;
        assert.throws(
          () => validateChunk(invalid, offset, offset === 11 ? 7 : 8, 42),
          /invalid trial chunk/,
        );
      }
      deliver();
    }
    await assert.rejects(failing, (error) => {
      assert.ok(error instanceof SourceTrialError);
      assert.match(error.message, /Trial 10 halted/);
      assert.equal(error.failure.execution.report.seed, 51);
      return true;
    });
    assert.deepEqual(sent, [0, 1, 2, 3, 11]);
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
  // Six outstanding chunks fill the three compute Workers' pipeline, even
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
        if (++computed === 5) full.resolve();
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
    assert.equal(dispatched, 6);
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

export async function checkSharedSwitchReport(controller, engine, source) {
  // The Worker aggregates binary chunks. Compare with the JSON report path,
  // then restore the delivered means and the underlying damage shares.
  const scorchSource = engine.editOptions(source, { iteration: 2 });
  const scorch = await controller.execute('SIMULATE_NTE', { source: scorchSource });
  const json = engine.invoke('aggregate_trials', {
    request: scorch.compiled.request,
    total: 2,
    reports: [42, 43].map(
      (seed) => engine.runSourceSample({ compiled: scorch.compiled, seed }).report,
    ),
    elapsed_ms: 0,
  }).data;
  const text = serializeReportBundle(
    { source: scorchSource, result: scorch, status: 'complete', failure: null, failedTrial: null },
    true,
  );
  const restored = await importReportFile(new File([text], 'scorch.json'), engine);
  const expected = json.aggregate.actors[3];
  assert.equal(expected.actions.qte.mean, 3);
  assert.equal(expected.actions.invoke.mean, 3);
  assert.ok(expected.action_damage.qte > 0 && expected.action_damage.invoke > 0);
  for (const run of [scorch, restored.result]) {
    const actor = run.aggregate.actors[3];
    assert.deepEqual(actor.actions, expected.actions);
    assert.deepEqual(actor.action_damage, expected.action_damage);
    assert.equal(actor.damage.mean, expected.damage.mean);
  }
}
