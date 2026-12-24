import { wasmBytes as bytes } from './fixtures/wasm.ts';
import assert from 'node:assert/strict';
import { SimulationController } from '../src/infrastructure/worker/controller.ts';
import {
  checkChunkRanges,
  checkCritTransport,
  checkObservationTransport,
  checkSharedSwitchReport,
  checkInstantReport,
  checkBufferedCancellation,
  checkOrderedFailures,
  stopWithGap,
  withoutTiming,
} from './parallel-trial-cases.mjs';
import { engine, getPresetSource } from './native-compiler.ts';
import { renderToStaticMarkup } from 'react-dom/server';
import { createElement } from 'react';
import { RunWarnings } from '../src/features/simulation/RunWarnings.tsx';
import { eventLocation } from '../src/domain/replay/source.ts';
import { createReplay } from '../src/domain/replay/model.ts';
import { installControlledTrialWorker, trialSource } from './fixtures/controlled_trial_worker.mjs';

import { compareScripts } from '../src/app/siteComparison.ts';
import { checkComparison } from './comparison-cases.mjs';
const source = trialSource(51);
const compiled = engine.compileSource(source).compiled;
assert.ok(compiled);
const direct = Array.from({ length: compiled.trials }, (_, i) =>
  engine.runSourceSample({ compiled, seed: 42 + i }),
);
function summarize(count, elapsed_ms) {
  return engine.invoke('aggregate_trials', {
    request: compiled.request,
    total: compiled.trials,
    reports: direct.slice(0, count).map((e) => e.report),
    elapsed_ms,
  }).data;
}
const summary = summarize(compiled.trials, 0);

checkChunkRanges(summary.samples);
checkCritTransport(engine);

{
  const blocked = engine.compileSource(`options duration=3 strict=false iteration=3;
    mint char lvl=80/80 awakening=0 talent=1 start_energy=0;
    target hp=100000000 def=0 resist%=0; active mint;
    mint burst, burst, attack; wait(3);`).compiled;
  engine.startSourceTrials(blocked);
  const chunk = engine.runSourceChunkBin({ compiled: blocked, start_offset: 0, count: 3 });
  const aggregate = engine.addSourceObservationsBin(chunk.observations_bin, 0, true);
  const [warning] = aggregate.rotation_warnings;
  assert.equal(warning.category, 'insufficient_energy');
  assert.equal(warning.affected_trials, 3);
  assert.equal(warning.actors[0].skipped, 6);
  assert.deepEqual(warning.actors[0].lines, [4]);
  const first = chunk.first_execution;
  const replay = createReplay(first.request, first.report);
  const blocks = replay.events.filter((e) => e.kind === 'rotation_warning');
  assert.equal(blocks.length, 2);
  assert.equal(eventLocation(first, blocks[0]).line, 4);
  assert.equal(blocks[0].actionCommand, undefined);
  const strip = renderToStaticMarkup(
    createElement(RunWarnings, {
      result: { aggregate, compiled: blocked, report: first.report },
      draft: 'Draft changed',
    }),
  );
  assert.match(strip, /aria-expanded="false"/);
  assert.match(strip, /Insufficient energy · Mint/);
  assert.match(strip, /Draft changed/);
  const mixed = renderToStaticMarkup(
    createElement(RunWarnings, {
      result: { aggregate, compiled: blocked, report: first.report },
      failed: {
        ...first,
        report: {
          ...first.report,
          rotation_warnings: [warning, { ...warning, category: 'redundant_swap' }],
        },
      },
    }),
  );
  assert.match(mixed, /2 notifications/);
}

{
  const high = engine.compileSource(`options duration=3 strict=false iteration=3;
    mint char lvl=80/80 awakening=0 talent=1 start_energy=0;
    mint add stats cr%=1.05;
    zero char lvl=80/80 awakening=0 talent=1;
    zero add stats cr%=1.15;
    target hp=100000000 def=0 resist%=0; active mint;
    mint burst, attack; wait(1); zero attack; wait(3);`).compiled;
  engine.startSourceTrials(high);
  const chunk = engine.runSourceChunkBin({ compiled: high, start_offset: 0, count: 3 });
  const aggregate = engine.addSourceObservationsBin(chunk.observations_bin, 0, true);
  const { report } = chunk.first_execution;
  assert.equal(aggregate.actors[0].crit_overcap.over_hits, report.crit_overcap[0].over_hits * 3);
  const render = (rotation_warnings, actors = aggregate.actors) =>
    renderToStaticMarkup(
      createElement(RunWarnings, {
        result: { aggregate: { ...aggregate, rotation_warnings, actors }, compiled: high, report },
      }),
    );
  const mixed = render(aggregate.rotation_warnings);
  assert.match(mixed, /2 notifications/);
  assert.doesNotMatch(mixed, /info-only/);
  assert.equal(mixed.match(/aria-expanded/g).length, 1);
  const info = render([]);
  assert.match(info, /info-only/);
  assert.match(info, /class="warning-text"><strong>CRIT Rate above 100%<\/strong>/);
  assert.equal(info.match(/class="run-info"/g).length, 1);
  assert.equal(info.match(/class="warning-actor"/g).length, 2);
  assert.match(info, /<span>Mint<\/span>.*<span>Zero<\/span>/);
  assert.match(render([], [aggregate.actors[0]]), /CRIT Rate above 100% · Mint/);
  assert.match(info, /hits \(100%\) · 100% of damage/);
  assert.match(info, /Excess · Min .*Avg .*Max /);
}

checkObservationTransport(engine, compiled, direct[0], summary);

const delivery = installControlledTrialWorker();
const controller = new SimulationController({
  wasmSource: bytes,
  workerCount: 1,
  timeoutMs: 30000,
});
try {
  const sequential = await controller.execute('SIMULATE_NTE', { source });
  const baseline = trialSource(3);
  const variants = [
    engine.editOptions(baseline, { seed: 68, iteration: 2 }),
    'bad !!!',
    baseline.replace('def=0', 'def=50'),
    trialSource(3, 'mint burst;'),
    trialSource(3, 'mint attack; wait(2);'),
  ];
  const comparison = await compareScripts(engine, controller, baseline, variants, () => {});
  assert.equal(comparison.seed, 42);
  assert.equal(comparison.trials, 3);
  const rows = comparison.candidates;
  assert.equal(rows[0].relativeDpsDelta, 0);
  for (const row of rows.slice(1, 4)) {
    assert.ok(row.error);
    assert.ok(!('relativeDps' in row));
  }
  assert.match(rows[2].error, /targets/);
  const last = await controller.execute('SIMULATE_NTE', { source: variants[4] });
  assert.equal(rows[4].relativeDps, last.aggregate.metrics.dps.relative.mean);
  assert.equal(rows[4].relativeDpsDelta, rows[4].relativeDps - comparison.baseline.relativeDps);
  await assert.rejects(compareScripts(engine, controller, 'bad !!!', variants, () => {}));
  controller.setWorkerCount(4);
  const updates = [];
  const compute = new Set();
  const sources = new Set();
  delivery.onRequest = (message, worker) => {
    if (message.wasmSource !== undefined) {
      assert.ok(!sources.has(worker), 'Engine bytes should be sent once per Worker');
      sources.add(worker);
    }
    if (message.type === 'RUN_SOURCE_CHUNK') compute.add(worker);
  };
  const result = await controller.execute(
    'SIMULATE_NTE',
    { source },
    { onUpdate: (r) => updates.push(r) },
  );
  delivery.onRequest = undefined;
  assert.equal(compute.size, 4);
  assert.ok(compute.has(controller.worker));
  assert.equal(sources.size, 4);
  assert.ok(updates.length >= 2);
  assert.equal(updates[0].aggregate.completed, 1);
  assert.equal(updates[0].partial, true);
  assert.equal(updates[0].samples.length, 1, 'Deltas cannot mutate an earlier delivered prefix');
  assert.deepEqual(withoutTiming(result), withoutTiming(sequential));
  for (const update of updates) {
    const n = update.samples.length;
    assert.deepEqual(update.samples, sequential.samples.slice(0, n));
    const expected = summarize(n, update.aggregate.elapsed_ms);
    assert.deepEqual(update.aggregate, expected.aggregate);
  }
  assert.equal(result.partial, false);
  await checkComparison(engine, result, updates[0]);
  assert.deepEqual(result.samples, summary.samples);
  assert.deepEqual(result.aggregate.metrics, summary.aggregate.metrics);
  assert.equal(result.samples[0].hps.relative, 0);
  assert.equal(result.samples[0].hps.absolute, 0);
  assert.equal(result.samples[0].shp.relative, 0);
  assert.equal(result.samples[0].shp.absolute, 0);
  assert.equal('sps' in result.samples[0], false);
  assert.equal('sps' in result.aggregate.metrics, false);
  assert.equal(result.aggregate.metrics.shp.relative.mean, 0);
  assert.equal(result.aggregate.metrics.shp.absolute.mean, 0);
  assert.equal(result.aggregate.metrics.gross_healing.mean, 0);
  assert.equal(result.aggregate.metrics.shield_absorbed.mean, 0);
  assert.equal(result.aggregate.quality, direct[0].report.quality);
  assert.equal(result.aggregate.game_dps_computed, direct[0].report.game_dps_computed);
  assert.deepEqual(result.request, direct[0].request);
  assert.deepEqual(result.report, direct[0].report);
  const inspection = await controller.execute('INSPECT_DAMAGE', { compiled, seed: 43 });
  assert.deepEqual(inspection, engine.invoke('inspect_source_damage', { compiled, seed: 43 }).data);
  assert.deepEqual(
    inspection.hits.map((hit) => hit.damage),
    direct[1].report.hit_receipts.map((hit) => hit.damage),
  );
  assert.ok(inspection.hits.some((hit) => hit.calculation?.stat));
  assert.ok(result.report.hit_receipts.every((hit) => !('calculation' in hit)));
  assert.deepEqual(result.occurrences, direct[0].occurrences);
  assert.equal(result.compiled.input.source, source);
  await checkSharedSwitchReport(controller, engine, getPresetSource('zankou-blackbird'));
  await checkInstantReport(controller, engine);
  const sample = await controller.execute('SOURCE_SAMPLE', { compiled: result.compiled, seed: 48 });
  assert.deepEqual(sample, direct[6]);
  const replay = createReplay(sample.request, sample.report);
  assert.equal(replay.stateAt(sample.report.absolute_elapsed_us).hits, sample.report.hits_settled);
  const bundle = await controller.execute('EXPORT_SOURCE_REPORT', {
    compiled: result.compiled,
    seed: sample.report.seed,
  });
  assert.equal(bundle.report.execution.report.seed, 48);
  assert.equal(bundle.report.execution.source, source);
  assert.deepEqual(bundle.report.execution, sample);
  assert.equal(
    bundle.report_json,
    engine.invoke('export_source_report', { compiled, seed: sample.report.seed }).data.report_json,
  );
  assert.equal(
    (await controller.execute('REPLAY_SOURCE_REPORT', { report_json: bundle.report_json }))
      .reconciled,
    true,
  );
  await assert.rejects(
    controller.execute('REPLAY_SOURCE_REPORT', {
      report_json: bundle.report_json.replace(bundle.report.source_sha256, '0'.repeat(64)),
    }),
    /identity mismatch/,
  );
  const compared = await controller.execute('COMPARE_SOURCE_REPORTS', {
    baseline: source,
    candidate: source,
    request: {
      schema_version: 1,
      seeds: [48],
      max_events_per_run: 1000,
      max_total_events: 4000,
      max_receipt_bytes: 1048576,
    },
  });
  assert.equal(compared.comparison.complete, true);
  assert.equal(compared.comparison.mean_dps_delta.numerator, '0');
  const stoppedWorker = controller.worker;
  const prefix = await stopWithGap(controller, delivery, source);
  assert.deepEqual(withoutTiming(prefix), withoutTiming(updates[0]));
  const draft = engine.editOptions(source, { seed: 100, duration: 15 });
  assert.notEqual(draft, prefix.compiled.input.source);
  const resumed = await controller.execute('SIMULATE_NTE', {
    source: prefix.compiled.input.source,
    resume: prefix,
  });
  assert.notEqual(controller.worker, stoppedWorker);
  assert.deepEqual(withoutTiming(resumed), withoutTiming(sequential));
  assert.equal(prefix.aggregate.elapsed_ms, 25);
  assert.ok(resumed.aggregate.elapsed_ms >= prefix.aggregate.elapsed_ms);
  const tamperedPrefix = structuredClone(prefix);
  tamperedPrefix.samples[0].seed++;
  await assert.rejects(
    controller.execute('SIMULATE_NTE', { source, resume: tamperedPrefix }),
    /retained sample mismatch/,
  );
  const limited = engine.compileSource(source, { maxSteps: 2000, maxActions: 200 }).compiled;
  assert.ok(limited);
  assert.notDeepEqual(limited.input.limits, prefix.compiled.input.limits);
  const limitedResume = await controller.execute('SIMULATE_NTE', {
    source,
    resume: { ...prefix, compiled: limited },
  });
  assert.deepEqual(limitedResume.samples, result.samples);
  assert.deepEqual(
    limitedResume.compiled,
    limited,
    'Resume retains the artifact actually validated and executed by Rust',
  );
  await assert.rejects(
    controller.execute('SIMULATE_NTE', {
      source: draft,
      resume: prefix,
    }),
    /Resume source differs/,
  );
  await assert.rejects(
    controller.execute('SIMULATE_NTE', {
      source,
      resume: { ...prefix, compiled: { ...prefix.compiled, engine_source_sha256: 'stale' } },
    }),
    /identity|fingerprint|differ|mismatch/,
  );
  const retried = await controller.execute('SIMULATE_NTE', { source });
  assert.deepEqual(retried.samples, result.samples);
  const failedSource = trialSource(51, 'mint burst;');
  await checkOrderedFailures(controller, delivery, source, failedSource, sequential, summarize);
  const failedCompiled = engine.compileSource(failedSource).compiled;
  const failed = await controller.execute('EXPORT_SOURCE_REPORT', {
    compiled: failedCompiled,
    seed: 42,
  });
  assert.equal(failed.report.execution.report.execution_completed, false);
  assert.equal(failed.report.damage.total.dps, null);
  assert.equal(
    (await controller.execute('REPLAY_SOURCE_REPORT', { report_json: failed.report_json }))
      .execution_completed,
    false,
  );

  const supportSource =
    'options iteration=2 duration=10 crit=fixed seed=42; ' +
    'iroi char lvl=80/80 awakening=0 talent=1 start_hp%=1.0; ' +
    'adler char lvl=80/80 awakening=0 talent=8 start_energy=0; ' +
    'target hp=100000000 def=0 resist%=0; ' +
    'active iroi; iroi skill; wait(1); adler swap; adler skill; wait_until(10);';
  const supportRun = await controller.execute('SIMULATE_NTE', { source: supportSource });
  assert.ok(supportRun.aggregate.metrics.hps.relative.mean > 0);
  assert.ok(supportRun.aggregate.metrics.hps.absolute.mean > 0);
  assert.equal(supportRun.samples[0].hps.relative, supportRun.aggregate.metrics.hps.relative.mean);
  assert.equal(supportRun.samples[0].hps.absolute, supportRun.aggregate.metrics.hps.absolute.mean);
  assert.equal(supportRun.aggregate.metrics.healing.mean, 0);
  assert.equal(
    supportRun.aggregate.metrics.excess_healing.mean,
    supportRun.aggregate.metrics.gross_healing.mean,
  );
  assert.equal(
    supportRun.aggregate.metrics.hps.relative.mean,
    supportRun.aggregate.metrics.gross_healing.mean / 10,
  );
  assert.equal(
    supportRun.aggregate.metrics.hps.absolute.mean,
    supportRun.aggregate.metrics.gross_healing.mean / 10,
  );
  assert.ok(supportRun.aggregate.metrics.shp.relative.mean > 0);
  assert.ok(supportRun.aggregate.metrics.shp.absolute.mean > 0);
  assert.equal(supportRun.samples[0].shp.relative, supportRun.aggregate.metrics.shp.relative.mean);
  assert.equal(supportRun.samples[0].shp.absolute, supportRun.aggregate.metrics.shp.absolute.mean);
  assert.equal(supportRun.aggregate.metrics.shield_absorbed.mean, 0);
  assert.equal('sps' in supportRun.samples[0], false);
  assert.equal('sps' in supportRun.aggregate.metrics, false);

  const compiledSupport = engine.compileSource(supportSource).compiled;
  const directSupportSample42 = engine.runSourceSample({ compiled: compiledSupport, seed: 42 });
  const directSupportSample43 = engine.runSourceSample({ compiled: compiledSupport, seed: 43 });
  const directSupport = engine.invoke('aggregate_trials', {
    request: directSupportSample42.request,
    total: 2,
    reports: [directSupportSample42.report, directSupportSample43.report],
    elapsed_ms: 0,
  }).data;
  assert.deepEqual(supportRun.samples[0].hps, directSupport.samples[0].hps);
  assert.deepEqual(supportRun.samples[0].shp, directSupport.samples[0].shp);
  assert.deepEqual(supportRun.aggregate.metrics.hps, directSupport.aggregate.metrics.hps);
  assert.deepEqual(supportRun.aggregate.metrics.shp, directSupport.aggregate.metrics.shp);

  for (const rotation of [
    'mint burst; zero burst; mint swap;',
    'hotori burst; while .hotori.time_stop.active { hotori attack; }',
  ]) {
    const pausedSource = `options duration=30 iteration=3 crit=fixed seed=42;
      mint char lvl=80/80 awakening=0 talent=1;
      zero char lvl=80/80 awakening=0 talent=1;
      hotori char lvl=80/80 awakening=0 talent=1;
      target hp=1000000000 def=0 resist%=0; active ${rotation.startsWith('hotori') ? 'hotori' : 'mint'};
      ${rotation} wait(60);`;
    const paused = await controller.execute('SIMULATE_NTE', { source: pausedSource });
    assert.equal(paused.request.clock_contract, 'relative-combat-v1');
    assert.equal(paused.request.timer_policy, 'paused-world-v1');
    assert.equal(paused.report.relative_elapsed_us, 30_000_000);
    assert.ok(paused.report.absolute_elapsed_us > 30_000_000);
    assert.ok(paused.report.timer_pauses.some((pause) => pause.kind === 'cinematic'));
    assert.equal(
      paused.report.timer_pauses.some((pause) => pause.kind === 'active_stop'),
      rotation.startsWith('hotori'),
    );
    for (const row of paused.samples) {
      const regenerated = await controller.execute('SOURCE_SAMPLE', {
        compiled: paused.compiled,
        seed: row.seed,
      });
      assert.equal(row.relative_elapsed_us, regenerated.report.relative_elapsed_us);
      assert.equal(row.absolute_elapsed_us, regenerated.report.absolute_elapsed_us);
      createReplay(regenerated.request, regenerated.report);
    }
    const recovery = paused.aggregate.energy_sources.find((s) => s.source === 'hotori_timepiece');
    if (rotation.startsWith('hotori')) assert.ok(recovery?.energy.mean > 0);
    let pausedPrefix;
    await assert.rejects(
      controller.execute(
        'SIMULATE_NTE',
        { source: pausedSource },
        {
          onUpdate: (value) => {
            pausedPrefix = value;
            controller.cancel();
          },
        },
      ),
      /cancelled/,
    );
    const tampered = structuredClone(pausedPrefix);
    tampered.samples[0].relative_elapsed_us++;
    await assert.rejects(
      controller.execute('SIMULATE_NTE', { source: pausedSource, resume: tampered }),
      /resume|prefix|observation|differ|mismatch/i,
    );
    const tamperedShp = structuredClone(pausedPrefix);
    tamperedShp.samples[0].shp.relative = (tamperedShp.samples[0].shp.relative ?? 0) + 1;
    await assert.rejects(
      controller.execute('SIMULATE_NTE', { source: pausedSource, resume: tamperedShp }),
      /resume|prefix|observation|differ|mismatch/i,
    );
    const tamperedScalar = structuredClone(pausedPrefix);
    tamperedScalar.samples[0].shp = 12.34;
    await assert.rejects(
      controller.execute('SIMULATE_NTE', { source: pausedSource, resume: tamperedScalar }),
      /resume|prefix|observation|differ|mismatch|TimeBasisPair|invalid type/i,
    );
    const continued = await controller.execute('SIMULATE_NTE', {
      source: pausedSource,
      resume: pausedPrefix,
    });
    assert.deepEqual(continued.samples, paused.samples);
    assert.deepEqual(continued.aggregate.metrics, paused.aggregate.metrics);
  }
  const wide = await controller.execute('SIMULATE_NTE', {
    source: `options duration=3 iteration=2 seed=42 crit=fixed;
      mint char lvl=80/80 awakening=0 talent=1;
      mint add stats atk=1000000 dmg%=100000000000;
      target hp=1 def=0 resist%=0; target hp=1 def=0 resist%=0;
      active mint; wait(1); mint attack;`,
  });
  const settled = wide.report.hit_receipts.reduce(
    (sum, hit) => sum + BigInt(hit.rounded_damage),
    0n,
  );
  assert.ok(settled > BigInt(Number.MAX_SAFE_INTEGER));
  assert.equal(wide.report.total_damage_exact, `${settled}/1`);
  assert.equal(wide.samples[0].damage, Number(settled));
  assert.equal(
    createReplay(wide.request, wide.report).stateAt(wide.report.absolute_elapsed_us).damage,
    Number(settled),
  );

  await checkBufferedCancellation(controller, delivery, source, sequential);
} finally {
  controller.terminateWorker();
  delete globalThis.Worker;
}
console.log(
  'Live source Worker: Rust summaries, seed samples, executed source, replay, deltas, stop/retry and admission diagnostics passed',
);
