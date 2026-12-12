import assert from 'node:assert/strict';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { createReplay } from '../src/domain/replay/model.ts';
import { applyActorDelta } from '../src/domain/reports/timeline-fold.ts';
import { actionMarker } from '../src/features/playback/RotationLanes';
import { ReplayStage } from '../src/features/playback/ReplayStage.tsx';
import { usePlayback } from '../src/features/playback/usePlayback.ts';

export function checkReplayMeters(wasm, compileNte, engine) {
  const { request } = compileNte(`options iteration=1 duration=6 crit=fixed;
    zero char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_cycle=100;
    mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_cycle=37;
    zankou char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
    nanally char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
    target hp=100000000 def=0 resist%=0; active zero; wait(1);`);
  request.actions = [
    { kind: 'switch_actor', timestamp_us: 1000000, target_actor_index: 1, cooldown_us: 0 },
    { kind: 'set_cycle_energy', timestamp_us: 2500000, actor_index: 1, energy: 73 },
  ];
  const report = wasm.simulateGame(request);
  assert.ok(report.execution_completed, report.halt_diagnostic);
  const model = createReplay(request, report);
  const balances = (time) => model.stateAt(time).actors.map((actor) => actor.cycle.current);
  assert.deepEqual(balances(999999), [100, 37, 100, 0]);
  assert.equal(balances(1000000)[0], 0);
  assert.equal(balances(2500000)[1], 73);
  assert.deepEqual(balances(0), [100, 37, 100, 0]);

  function MeterPlayback() {
    const playback = usePlayback(request, report, true);
    return createElement(ReplayStage, { playback });
  }
  const markup = renderToStaticMarkup(createElement(MeterPlayback));
  assert.equal((markup.match(/role="meter" aria-label="Cycle"/g) ?? []).length, 4);
  assert.match(markup, /aria-valuemax="100" aria-valuenow="37"/);
  assert.match(markup, /transform:scaleX\(0\.37\)/);
  checkReplayInitialEnergy(engine);
  checkReplayStructuralHp(engine);
}

function checkReplayInitialEnergy(engine) {
  const encounter = `options duration=30 crit=fixed;
    jiuyuan char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
    hotori char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
    target hp=1000000000 def=0 resist%=0;`;
  const sample = (rotation) => {
    const { compiled } = engine.compileSource(`${encounter} ${rotation}`);
    const execution = engine.runSourceSample({ compiled, seed: 42 });
    assert.ok(execution.report.execution_completed, execution.report.halt_diagnostic);
    return execution;
  };
  const { request, report } = sample('active jiuyuan; jiuyuan burst;');
  const model = createReplay(request, report);
  assert.equal(model.stateAt(0).actors[0].energy, 0);

  function InitialPlayback() {
    const playback = usePlayback(request, report, true);
    return createElement(ReplayStage, { playback });
  }
  const markup = renderToStaticMarkup(createElement(InitialPlayback));
  assert.equal((markup.match(/<span>Energy<\/span>/g) ?? []).length, 2);
  assert.match(markup, /class="replay-energy-value">100 \/ 100</);
  assert.match(markup, /class="replay-energy-value">120 \/ 120</);

  const hotori = sample('active hotori; hotori burst;');
  const hotoriModel = createReplay(hotori.request, hotori.report);
  const stop = hotori.report.timer_pauses.find((pause) => pause.kind === 'active_stop');
  const activeHotori = hotoriModel.stateAt(stop.start_absolute_us + 1).actors[1];
  assert.equal(activeHotori.energy, 0);
  assert.equal(activeHotori.spent, 120);
}

function checkReplayStructuralHp(engine) {
  const { compiled } = engine.compileSource(`options duration=10 crit=fixed;
    fadia char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_cycle=100;
    daffodil char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
    target hp=1000000 def=1080 resist%=0.9; active fadia; daffodil swap; wait(8);`);
  const { request, report } = engine.runSourceSample({ compiled, seed: 42 });
  const change = report.structural_hp_changes.find((entry) => entry.recipient.kind === 'target');
  assert.ok(change.hp_before > change.hp_after, 'Nova expiry must clamp current target HP');
  const playback = createReplay(request, report);
  const before = playback.stateAt(change.time_us - 1);
  const after = playback.stateAt(change.time_us);
  assert.equal(after.targets[0].hp, change.hp_after);
  assert.equal(after.targets[0].max, change.max_hp_after);
  assert.equal(after.damage, before.damage);
  assert.throws(
    () => createReplay(request, { ...report, structural_hp_changes: [] }),
    /Final target HP does not reconcile/,
  );
}

export function checkReplayStateValidation(request, report) {
  assert.ok((report.buff_catalog?.length ?? 0) > 0);
  const badBuffCatalog = structuredClone(report);
  badBuffCatalog.buff_catalog[0].id = '';
  assert.throws(() => createReplay(request, badBuffCatalog), /buff_catalog contains invalid/);
  const snapshotOnEvent = structuredClone(report);
  snapshotOnEvent.state_timeline[1].buffs = [];
  assert.throws(() => createReplay(request, snapshotOnEvent), /buff_diff instead of buffs/);
  const emptyBuffDiff = structuredClone(report);
  emptyBuffDiff.state_timeline[1].buff_diff = { upsert: [], remove: [] };
  assert.throws(() => createReplay(request, emptyBuffDiff), /Empty buff_diff/);
  const badBuffRemove = structuredClone(report);
  badBuffRemove.state_timeline[1].buff_diff = { upsert: [], remove: [999999] };
  assert.throws(() => createReplay(request, badBuffRemove), /inactive instance_id/);
  const removeFrameIdx = report.state_timeline.findIndex(
    (frame, index) => index > 0 && (frame.buff_diff?.remove?.length ?? 0) > 0,
  );
  assert.ok(removeFrameIdx > 0);
  const conflictingDiff = structuredClone(report);
  const removedId = conflictingDiff.state_timeline[removeFrameIdx].buff_diff.remove[0];
  conflictingDiff.state_timeline[removeFrameIdx].buff_diff.upsert = [
    { instance_id: removedId, buff_def_id: 0, stacks: 1, duration: { kind: 'permanent' } },
  ];
  assert.throws(() => createReplay(request, conflictingDiff), /cannot both remove and upsert/);
  const lastEnergyFrameIdx =
    report.state_timeline
      .slice(1, -1)
      .findLastIndex((frame) => frame.actors?.some((a) => a.energy !== undefined)) + 1;
  assert.ok(lastEnergyFrameIdx > 0);
  const badActorDelta = structuredClone(report);
  const energyDelta = badActorDelta.state_timeline[lastEnergyFrameIdx].actors.find(
    (a) => a.energy !== undefined,
  );
  energyDelta.energy++;
  assert.throws(() => createReplay(request, badActorDelta), /final.*state/);
  assert.equal(
    applyActorDelta(
      { ...report.final_actor_states[0], charge_remainder: '1/2' },
      { slot: 0, charge_remainder: null },
    ).charge_remainder,
    undefined,
  );
}

export function checkStudioReplayValidation(presetId, execution) {
  if (presetId === 'lacrimosa-quickswap') {
    const nightmare = execution.report.metadata_catalog.findIndex(
      (entry) => entry.packet.damage_effect_id === 'GE_Player_Lacrimosa_Blood_Damage',
    );
    assert.ok(nightmare >= 0, 'Lacrimosa Nightmare must be reached');
    const missingSemantic = structuredClone(execution.report);
    delete missingSemantic.metadata_catalog[nightmare].packet.semantic_provenance;
    assert.throws(
      () => createReplay(execution.request, missingSemantic),
      /Packet semantic tags have no provenance/,
    );
    const missingBinding = structuredClone(execution.report);
    delete missingBinding.metadata_catalog[nightmare].binding.provenance;
    assert.throws(
      () => createReplay(execution.request, missingBinding),
      /Non-direct action\/packet binding has no provenance/,
    );
  }
  if (presetId === 'nanally-blossom') {
    const orphanCost = structuredClone(execution.report);
    const utility = orphanCost.trace.find((event) => event.event_kind === 'utility_ability');
    assert.ok(utility, 'Nanally removal must reach a utility admission');
    utility.event_kind = 'not_an_admission';
    assert.throws(
      () => createReplay(execution.request, orphanCost),
      /Energy cost outside action admission/,
    );
  }
  if (presetId === 'zankou-blackbird') {
    const missingOrigin = structuredClone(execution.report);
    const supportBreak = missingOrigin.hit_receipts.find(
      (hit) => hit.break_contribution && hit.switch_origin?.kind === 'support',
    );
    assert.ok(supportBreak, 'Persistent Support damage must reach Break');
    delete supportBreak.switch_origin;
    assert.throws(
      () => createReplay(execution.request, missingOrigin),
      /Hit receipt command identity differs/,
    );
  }
}

export function checkSharedSwitch({ request, report }, playback) {
  const reversed = createReplay(request, {
    ...report,
    action_metadata_ledger: report.action_metadata_ledger.toReversed(),
  });
  for (const model of [playback, reversed]) {
    const switchCasts = model.events.filter((event) => event.admitted?.command_index === 93);
    assert.deepEqual(
      switchCasts.map((event) => [event.owner, event.admitted.ability_id, actionMarker(event)]),
      [
        [3, 'GA_Daffodill_QTE', 'Q'],
        [3, 'GA_Daffodill_Melee', '·'],
      ],
    );
  }
  const conflicting = structuredClone(report);
  const qte = conflicting.action_metadata_ledger.find(
    (entry) => entry.ability_id === 'GA_Daffodill_QTE' && entry.command_indices.includes(93),
  );
  qte.command_indices.push(93);
  assert.throws(
    () => createReplay(request, conflicting),
    /Missing admitted energy cost observation/,
  );
  qte.command_indices.pop();
  const other = structuredClone(conflicting.metadata_catalog[qte.metadata_id]);
  other.action.input_role = 'other';
  conflicting.action_metadata_ledger.push({
    ...qte,
    command_indices: [93],
    metadata_id: conflicting.metadata_catalog.push(other) - 1,
  });
  assert.throws(() => createReplay(request, conflicting), /Conflicting admitted action/);
}

export function checkJumpControl(engine) {
  const jump = engine.runSourceSample({
    compiled: engine.compileSource(
      `options duration=5 seed=42 crit=fixed;
    mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
    target hp=100000000 def=0 resist%=0; active mint; mint jump;`,
    ).compiled,
    seed: 42,
  });
  assert.equal(jump.report.player_input_receipts[0].input, 'jump');
  const jumpReplay = createReplay(jump.request, jump.report);
  assert.equal(jumpReplay.events.find((event) => event.kind === 'jump').action, 'Jump');
  assert.ok(!jumpReplay.events.some((event) => event.admitted));
}
