import { stringifyLosslessJson } from '../src/infrastructure/storage/lossless-json.ts';
import { wasmBytes } from './fixtures/wasm.ts';
import assert from 'node:assert/strict';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { SamplePage } from '../src/features/playback/SamplePage.tsx';
import { createReplay } from '../src/domain/replay/model.ts';
import { SimulationController, SourceTrialError } from '../src/infrastructure/worker/controller.ts';
import {
  installControlledTrialWorker,
  trialSource,
  failOnCrit,
} from './fixtures/controlled_trial_worker.mjs';
import { importReportFile, serializeReportBundle } from '../src/infrastructure/storage/files.ts';

async function workerReports() {
  const source = `options duration=12 iteration=3 seed=42 crit=random;
    mint char lvl=80/80 awakening=0 talent=8;
    zero char lvl=80/80 gender=female awakening=0 talent=8;
    target hp=100000000 def=1080 resist%=0.2 break_gauge=30 broken_duration=3;
    active mint; mint attack; wait_until(2);
    set target.t0.break_gauge=0; mint skill; wait(15);`;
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
    const retrySource = `options strict=false stop=victory iteration=2 stamina_capacity=100
      initial_stamina=0 stamina_use_efficiency%=1 stamina_recovery_rate=10;
      mint char lvl=80/80 awakening=0 talent=8;
      mint add stats cr%=1.05;
      target hp=100000000 def=0 resist%=0; active mint; mint dash, dash; wait(1); mint skill; wait(2);`;
    const retry = {
      ...completed,
      source: retrySource,
      result: await controller.execute('SIMULATE_NTE', { source: retrySource }),
    };
    const largeSource = `options duration=3 strict=false iteration=51 seed=42;
      mint char lvl=80/80 awakening=0 talent=1;
      mint add stats cr%=1.05 atk=2000000000000001;
      target hp=9007199254740991 def=0 resist%=0; active mint; mint skill; wait(3);`;
    const large = {
      ...completed,
      source: largeSource,
      result: await controller.execute('SIMULATE_NTE', { source: largeSource }),
    };
    const singleSource = largeSource
      .replace('iteration=51', 'iteration=1')
      .replace('2000000000000001', '4000000000000000');
    const single = {
      ...completed,
      source: singleSource,
      result: await controller.execute('SIMULATE_NTE', { source: singleSource }),
    };
    const capSource = `options duration=3 strict=false iteration=2 seed=42;
      mint char lvl=80/80 awakening=0 talent=1; mint add stats cr%=0.95;
      target hp=100000000 def=0 resist%=0; active mint; mint skill; wait(3);`;
    const cap = {
      ...completed,
      source: capSource,
      result: await controller.execute('SIMULATE_NTE', { source: capSource }),
    };
    return { completed, foreign, failed, pending, retry, large, single, cap };
  } finally {
    controller.terminateWorker();
    if (previous === undefined) delete globalThis.Worker;
    else globalThis.Worker = previous;
  }
}

export async function checkTrialIdentity(engine) {
  const { completed, foreign, failed, pending, retry, large, single, cap } = await workerReports();
  const load = (text) => importReportFile(new File([text], 'trials.json'), engine);
  const read = (bundle) => load(stringifyLosslessJson(bundle));
  async function rejectEdits(bundle, edits) {
    for (const edit of edits) {
      const bad = structuredClone(bundle);
      edit(bad);
      await assert.rejects(read(bad), /simulation report data/i, String(edit));
    }
  }
  const capped = JSON.parse(serializeReportBundle(cap));
  await read(capped);
  assert.equal(capped.report.hit_receipts[0].crit_rate, '1/1');
  assert.equal(capped.aggregate.actors[0].crit_overcap, undefined);
  const corrupt = structuredClone(capped.report);
  corrupt.hit_receipts[0].critical = false;
  assert.throws(() => createReplay(capped.request, corrupt), /CRIT Rate/);

  const addSummary = (min, mean, max) => (v) => {
    v.aggregate.actors[0].crit_overcap = {
      eligible_hits: 4,
      over_hits: 2,
      damage_share: 0.5,
      min_excess: min,
      mean_excess: mean,
      max_excess: max,
    };
  };
  await rejectEdits(capped, [
    addSummary(1e308, 1.7e308, 1.1e308),
    addSummary(1e308, 1e308, 1e308),
    addSummary(1e20, 1e20, 1e20),
    addSummary(1e-21, 1e-21, 1e-21),
    addSummary(0.1, 0.1 + 1e-14, 0.1),
    (v) => (v.report.hit_receipts[0].critical = false),
  ]);
  const retried = JSON.parse(serializeReportBundle(retry));
  const restored = (await read(retried)).result;
  assert.deepEqual(restored.aggregate.rotation_warnings, retry.result.aggregate.rotation_warnings);
  assert.equal(restored.aggregate.actors[0].crit_overcap.damage_share, 1);
  const events = createReplay(restored.request, restored.report).events;
  assert.equal(events.filter((event) => event.blockedCommand !== undefined).length, 3);
  assert.equal(restored.report.player_input_receipts.length, 2);
  await rejectEdits(retried, [
    (v) => (v.aggregate.actors[0].crit_overcap.over_hits = 0),
    (v) => Object.assign(v.aggregate.actors[0].crit_overcap, { eligible_hits: 90, over_hits: 90 }),
    (v) => delete v.aggregate.actors[0].crit_overcap,
    (v) => (v.aggregate.actors[0].crit_overcap.damage_share = 0),
    (v) => (v.report.crit_overcap = 'invalid'),
    (v) => (v.report.crit_overcap = []),
    (v) => (v.report.crit_overcap[0].over_hits = 0),
    (v) => (v.report.crit_overcap[0].over_damage = '001'),
    (v) => (v.report.crit_overcap[0].over_damage = 1),
    (v) => (v.report.crit_overcap[0].total_excess = '1/1'),
    (v) => (v.aggregate.actors[0].crit_overcap.damage_share = 1.1),
    (v) => (v.request.relaxed_crit = false),
    (v) => (v.aggregate.rotation_warnings = {}),
    (v) => (v.aggregate.rotation_warnings[0].actors[0].lines = [0]),
    (v) => (v.report.rotation_blocks[0].actor_index = 99),
    (v) => (v.request.rotation_blocks = {}),
  ]);
  const pooled = (await load(serializeReportBundle(large))).result;
  assert.equal(pooled.aggregate.actors[0].crit_overcap.damage_share, 1);
  const singleText = serializeReportBundle(single);
  await load(singleText);
  const one = JSON.parse(singleText);
  await rejectEdits(one, [
    (v) => (v.aggregate.actors[0].crit_overcap.damage_share = 0.9),
    (v) => (v.aggregate.actors[0].crit_overcap.min_excess = 0.01),
    (v) => (v.aggregate.actors[0].crit_overcap.mean_excess = 0.09),
    (v) => (v.aggregate.actors[0].crit_overcap.max_excess = 0.2),
    (v) => (v.report.crit_overcap[0].over_damage = Number(v.report.crit_overcap[0].over_damage)),
  ]);
  const success = JSON.parse(serializeReportBundle(completed));
  const { request, report, party } = (await read(success)).result;
  await read({ ...success, request: { ...request, relaxed_crit: false } });
  assert.equal(party.actors[1].gender, 'female');
  assert.equal(request.actors[1].gender, 'female');
  const replayEvents = createReplay(request, report).events;
  assert.deepEqual(
    replayEvents.filter((e) => e.hit?.break_contribution).map((e) => [e.time, e.owner]),
    [
      [2_000_000, 0],
      [2_000_000, 1],
    ],
  );
  // Discord is triggered by the second switch. Adler contributes to Break
  // even though he is no longer one of the two switch participants.
  const discord = engine.compileSource(`options duration=12 seed=42 crit=fixed;
    adler char lvl=80/80 awakening=0 talent=8 start_cycle=100;
    lacrimosa char lvl=80/80 awakening=0 talent=8 start_cycle=100;
    blackbird char lvl=80/80 awakening=0 talent=8;
    target hp=100000000 def=1080 resist%=0.2 break_gauge=15 max_break_gauge=30
      broken_duration=5 discord_fraction%=0.5;
    active adler; lacrimosa swap; wait_until(2); blackbird swap; wait(15);`);
  const execution = engine.runSourceSample({ compiled: discord.compiled, seed: 42 });
  assert.ok(execution.report.execution_completed);
  assert.deepEqual(
    createReplay(execution.request, execution.report)
      .events.filter((e) => e.hit?.break_contribution)
      .map((e) => [e.owner, e.hit.switch_origin.kind]),
    [
      [0, 'esper_cycle'],
      [1, 'esper_cycle'],
      [2, 'esper_cycle'],
    ],
  );
  // The enhancement owner is outside the switch. They settle the original
  // Nova and supply the level and Cycle Intensity for the new one.
  for (const [slug, title, fixedDamage] of [
    ['blackbird', 'Thrushsong', 15],
    ['nitsa', 'Discovered Check', 1651],
  ]) {
    const offField = engine.compileSource(`options duration=12 seed=42 crit=fixed;
      ${slug} char lvl=80/80 awakening=0 talent=8;
      daffodil char lvl=80/80 awakening=0 talent=8;
      haniel char lvl=80/80 awakening=0 talent=8 start_cycle=100;
      target lvl=80 hp=100000000 def=1080 resist%=0.2 original_atk=1000;
      active haniel; daffodil swap; wait_until(1.5); daffodil attack; wait(15);`);
    const { request, report } = engine.runSourceSample({ compiled: offField.compiled, seed: 42 });
    assert.ok(report.execution_completed);
    const owned = createReplay(request, report).events.filter((e) => e.hit && e.owner === 0);
    const effect = (event) =>
      report.metadata_catalog[event.hit.metadata_id].packet.damage_effect_id;
    const settlement = owned.find((event) => effect(event) === 'GE_Reaction_4_new_1042_Damage');
    assert.equal(settlement.action, title);
    assert.deepEqual(
      owned
        .filter((event) => event === settlement || effect(event) === 'ntesim.reaction.nova')
        .map((event) => [event.time, event.hit.applied_hp_loss]),
      [
        [745_033 + 5_100_000, fixedDamage],
        [745_033 + 5_100_000 + 5_000_000, 36_000],
      ],
    );
    const wrongOwner = structuredClone(report);
    wrongOwner.hit_receipts[report.hit_receipts.indexOf(settlement.hit)].actor_index = 1;
    assert.throws(() => createReplay(request, wrongOwner), /initiating participants/);
  }
  await rejectEdits(success, [
    (v) => (v.report.crit_overcap = []),
    (v) => (v.party.actors[1].gender = 'male'),
    (v) => {
      for (const data of [v.party, v.compiled.request, v.request])
        data.actors[1].gender = 'invalid';
    },
    (v) => {
      for (const data of [v.compiled.request, v.request])
        data.actors[1].character_id = 'character:1003';
    },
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
