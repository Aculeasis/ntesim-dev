import assert from 'node:assert/strict';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { createReplay } from '../src/domain/replay/model.ts';
import { castHits } from '../src/domain/replay/damage.ts';
import { eventLocation } from '../src/domain/replay/source.ts';
import { logCategory } from '../src/features/playback/eventLogRows.ts';
import { applyActorDelta, buffAt } from '../src/domain/reports/timeline-fold.ts';
import { actionMarker } from '../src/features/playback/RotationLanes';
import { CombatStats } from '../src/features/playback/CombatStats';
import { TargetStats } from '../src/features/playback/TargetStats';
import { effects } from '../src/features/playback/inspection';
import { ReplayStage } from '../src/features/playback/ReplayStage.tsx';
import { StatePanel } from '../src/features/playback/StatePanel.tsx';
import { usePlayback } from '../src/features/playback/usePlayback.ts';

export function checkReplayMeters(wasm, compileNte, engine) {
  const { request } = compileNte(`options iteration=1 duration=6 crit=fixed;
    zero char lvl=80/80 awakening=0 talent=1 start_cycle=100;
    mint char lvl=80/80 awakening=0 talent=1 start_cycle=37;
    zankou char lvl=80/80 awakening=0 talent=1;
    nanally char lvl=80/80 awakening=0 talent=1;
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
  assert.doesNotMatch(markup, /Initial state/);
  function BetweenEvents() {
    const playback = usePlayback(request, report, true);
    return createElement(StatePanel, { playback: { ...playback, state: model.cursorAt(2534000) } });
  }
  const header = renderToStaticMarkup(createElement(BetweenEvents)).replace(/<[^>]*>/g, '');
  assert.match(header, /Absolute 2\.534s · Team \/ system · State \d+/);
  checkReplayInitialEnergy(engine);
  checkHeldStamina(engine);
  checkLiveEfficiency(engine);
  checkWeaponElementBonus(engine);
  checkReplayStructuralHp(engine);
  checkTargetStats(engine);
}

function checkTargetStats(engine) {
  function replay(source) {
    const { compiled, diagnostics } = engine.compileSource(source + ' wait(.duration);');
    assert.ok(compiled, JSON.stringify(diagnostics));
    const { request, report } = engine.runSourceSample({ compiled, seed: 42 });
    assert.ok(report.execution_completed, report.halt_diagnostic);
    return createReplay(request, report);
  }
  function statsAt(model, slot, time) {
    const state = model.inspectedState(model.stateAt(time));
    const { parts } = effects(model, state, slot, true);
    return renderToStaticMarkup(
      createElement(TargetStats, {
        input: model.request.targets[slot],
        live: state.native.targets[slot],
        initialAttack: model.report.state_timeline[0].targets[slot].attack,
        parts,
      }),
    );
  }
  const text = (markup) => markup.replace(/<[^>]*>/g, '');
  const blackbird = replay(`options duration=40 crit=fixed;
    blackbird char lvl=80/80 awakening=[5] talent=8;
    hotori char lvl=80/80 awakening=[] talent=8;
    target hp=1000000000 def=1080 resist%=0.2 psyche%=0.05;
    target hp=1000000000 def=1080 resist%=0.2 psyche%=0.3;
    active blackbird; blackbird attack; hotori swap; hotori burst; wait(40);`);
  const firstHit = blackbird.report.hit_receipts[0].time_us;
  const initial = statsAt(blackbird, 0, 0);
  assert.match(text(initial), /Psyche RES5%Psyche RES · 5%/);
  assert.doesNotMatch(initial, /base RES|class="loss"|<span>ATK<\/span>/);
  const reduced = statsAt(blackbird, 0, firstHit);
  assert.match(reduced, /Psyche RES<\/span><b>5%<small class="loss"> -8%/);
  assert.match(text(reduced), /5% − 8% = -3%/);
  assert.match(text(reduced), /Chaos RES20% -8%20% − 8% = 12%/);
  assert.match(text(reduced), /Mental RES20%Mental RES · 20%/);
  assert.match(text(statsAt(blackbird, 1, firstHit)), /Psyche RES30% -8%30% − 8% = 22%/);
  const pause = blackbird.report.timer_pauses.find((p) => p.kind === 'cinematic');
  assert.ok(pause);
  assert.match(text(statsAt(blackbird, 0, pause.start_absolute_us + 1)), /5% − 8% = -3%/);
  const gap = blackbird.inspectedState(blackbird.stateAt(45_000_000));
  const expired = effects(blackbird, gap, 0, true);
  assert.ok(expired.expired);
  assert.equal(expired.active.length, 0);
  // Like character stats, target stats stay at the recorded boundary during an idle gap.
  assert.match(text(statsAt(blackbird, 0, gap.time)), /5% − 8% = -3%/);
  assert.doesNotMatch(statsAt(blackbird, 0, blackbird.horizon), /class="loss"/);
  assert.equal(statsAt(blackbird, 0, 0), initial);
  assert.equal(statsAt(blackbird, 0, firstHit), reduced);

  const sakiri = replay(`options duration=35 crit=fixed;
    sakiri char lvl=80/80 awakening=[] talent=8;
    target hp=1000000000 def=1500 base_def=1000 resist%=0.2 control_immune=false;
    target hp=1000000000 def=1500 base_def=1000 resist%=0.2 control_immune=true;
    active sakiri; sakiri burst; sakiri attack; wait(35);`);
  const control = sakiri.report.hit_receipts.find((hit) => hit.control_applications?.length);
  assert.ok(control);
  assert.match(text(statsAt(sakiri, 0, control.time_us)), /DEF1,500 -1001,500 − 100 = 1,400/);
  assert.match(statsAt(sakiri, 0, control.time_us), /class="loss"> -100/);
  assert.doesNotMatch(statsAt(sakiri, 1, control.time_us), /class="loss"/);
  assert.doesNotMatch(statsAt(sakiri, 0, sakiri.horizon), /class="loss"/);
  const clamped = renderToStaticMarkup(
    createElement(TargetStats, {
      input: sakiri.request.targets[0],
      live: { ...sakiri.report.final_target_states[0], attack: '0/1' },
      initialAttack: '0/1',
      parts: (key, scale = 1) => (key === 'def_percent_reduction' ? [2 * scale] : []),
    }),
  );
  assert.match(text(clamped), /DEF1,500 -1,5001,500 − 2,000 \+ 500 = 0/);
  assert.match(text(clamped), /ATK0ATK · 0/);

  const linko = replay(`options duration=5 crit=fixed;
    linko char lvl=80/80 awakening=[] talent=8;
    sakiri char lvl=80/80 awakening=[] talent=8;
    target hp=1000000000 def=1080 resist%=0.2;
    active linko; linko skill[sync="sakiri"]; wait(5);`);
  const strike = linko.report.hit_receipts.find(
    (hit) =>
      linko.report.metadata_catalog[hit.metadata_id].packet.damage_effect_id ===
      'GE_Player_Radio072_LTE_Damage',
  );
  assert.ok(strike);
  assert.match(text(statsAt(linko, 0, strike.time_us)), /Incantation RES20% -8%20% − 8% = 12%/);
  assert.doesNotMatch(statsAt(linko, 0, strike.time_us), /-16%/);

  const nitsa = replay(`options duration=35 crit=fixed;
    nitsa char lvl=80/80 awakening=[1] talent=8;
    target hp=1000000000 def=1080 resist%=0.2;
    active nitsa; nitsa skill:3; nitsa attack[hold=3s]; nitsa attack; wait(35);`);
  const stackFrame = nitsa.report.state_timeline.find((frame) =>
    frame.buff_diff?.upsert?.some(
      (ref) =>
        ref.stacks === 2 &&
        nitsa.report.buff_catalog[ref.buff_def_id].id === 'nitsa.mental_resistance',
    ),
  );
  assert.ok(stackFrame);
  assert.match(text(statsAt(nitsa, 0, stackFrame.time_us)), /Mental RES20% -8%20% − 8% = 12%/);

  const haniel = replay(`options duration=12 crit=fixed;
    haniel char lvl=80/80 awakening=[] talent=8 start_cycle=100;
    daffodil char lvl=80/80 awakening=[] talent=8;
    target hp=1000000000 def=1080 resist%=0.2 original_atk=1000;
    active haniel; daffodil swap; wait(12);`);
  const transfer = haniel.report.atk_transfers[0];
  assert.ok(transfer);
  const currentAttack =
    Number(transfer.target_atk_after.split('/')[0]) /
    Number(transfer.target_atk_after.split('/')[1]);
  const lost = Number((1000 - currentAttack).toFixed(2));
  assert.ok(statsAt(haniel, 0, transfer.time_us).includes(`class="loss"> -${lost}`));
  assert.ok(
    text(statsAt(haniel, 0, transfer.time_us)).includes(`1,000 − ${lost} = ${currentAttack}`),
  );
}

function combatStatsAt(model, slot, time) {
  const state = model.inspectedState(model.stateAt(time));
  const { parts } = effects(model, state, slot, false);
  return renderToStaticMarkup(
    createElement(CombatStats, {
      actor: model.request.actors[slot],
      live: state.native.inspection[slot],
      parts,
    }),
  ).replace(/<[^>]*>/g, '');
}

function checkWeaponElementBonus(engine) {
  const { compiled } = engine.compileSource(`options duration=12 crit=fixed;
    haniel char lvl=80/80 awakening=0 talent=8;
    haniel add weapon=fork_bitgame refine=1;
    chiz char lvl=80/80 awakening=0 talent=8;
    chiz add weapon=fork_mamen refine=1 fons=250000;
    target hp=100000000 def=1080 resist%=0.2; active haniel;
    haniel attack; wait(2); chiz swap; wait(2); haniel swap; wait(12);`);
  const { request, report } = engine.runSourceSample({ compiled, seed: 42 });
  assert.ok(report.execution_completed, report.halt_diagnostic);
  const model = createReplay(request, report);
  const [leave, enter] = report.trace.filter((event) => event.event_kind === 'switch_actor');
  assert.match(combatStatsAt(model, 1, 0), /Cosmos 5%/);
  assert.match(combatStatsAt(model, 0, 0), /Psyche 12%/);
  const firstHit = report.hit_receipts[0].time_us;
  assert.match(combatStatsAt(model, 0, firstHit), /Psyche 12%/);
  assert.match(combatStatsAt(model, 0, firstHit + 99_999), /Psyche 12%/);
  assert.match(combatStatsAt(model, 0, firstHit + 100_000), /Psyche 14%/);
  assert.match(combatStatsAt(model, 0, leave.time_us), /Psyche 14%/);
  assert.match(combatStatsAt(model, 0, enter.time_us), /Psyche 12%/);
}

function checkLiveEfficiency(engine) {
  const { compiled } = engine.compileSource(`options duration=12 crit=fixed;
    exe char lvl=80/80 awakening=[2,4,6] talent=8;
    chiz char lvl=80/80 awakening=0 talent=8;
    chiz add stats ce%=0.33;
    target hp=100000000 def=1080 resist%=0.2; active exe;
    exe attack; wait(2); chiz swap; chiz attack; wait(2); exe swap; wait(12);`);
  const { request, report } = engine.runSourceSample({ compiled, seed: 42 });
  assert.ok(report.execution_completed, report.halt_diagnostic);
  const model = createReplay(request, report);
  const stats = (slot, time) => combatStatsAt(model, slot, time);
  const [enter, leave] = report.trace.filter((event) => event.event_kind === 'switch_actor');
  assert.match(stats(0, 0), /Charge efficiency100% \+25%100% \+ 25% = 125%/);
  assert.match(stats(1, enter.time_us), /Charge efficiency133% \+20%133% \+ 20% = 153%/);
  assert.match(stats(1, leave.time_us), /Charge efficiency133%Charge efficiency · 133%/);
}

function checkHeldStamina(engine) {
  const { compiled } = engine.compileSource(`options duration=8 crit=fixed
    stamina_capacity=100 initial_stamina=100 stamina_use_efficiency%=1 stamina_recovery_rate=0;
    mint char lvl=80/80 awakening=0 talent=8;
    target hp=1000000 def=1080 resist%=0.2;
    active mint; mint attack[hold=3s]; wait(8);`);
  const { request, report } = engine.runSourceSample({ compiled, seed: 42 });
  assert.ok(report.execution_completed, report.halt_diagnostic);
  const { spends } = report.combat_stamina;
  assert.ok(spends.length > 1 && spends.every((spend) => spend.command_index === 0));
  const model = createReplay(request, report);
  for (const spend of spends) {
    assert.equal(model.stateAt(spend.time_us - 1).native.stamina.current, spend.before);
    assert.equal(model.stateAt(spend.time_us).native.stamina.current, spend.after);
  }
}

function checkReplayInitialEnergy(engine) {
  const encounter = `options stop=victory crit=fixed;
    jiuyuan char lvl=80/80 awakening=0 talent=1;
    hotori char lvl=80/80 awakening=0 talent=1;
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
  const nightmare = engine.compileSource(`options duration=4 crit=fixed;
    lacrimosa char lvl=80/80 awakening=[5] talent=1 start_hp%=0.1;
    target hp=1000000 def=0 resist%=0; active lacrimosa; lacrimosa skill; wait(4);`);
  const sample = engine.runSourceSample({ compiled: nightmare.compiled, seed: 42 });
  const loss = sample.report.structural_hp_changes.find((entry) => entry.cause === 'nightmare');
  const replay = createReplay(sample.request, sample.report);
  const target = replay.stateAt(loss.time_us).targets[0];
  assert.equal(target.hp, loss.hp_after);
  assert.equal(target.max, loss.max_hp_after);
  const invalid = structuredClone(sample.report);
  invalid.structural_hp_changes[0].hp_after++;
  assert.throws(() => createReplay(sample.request, invalid), /Invalid target structural HP change/);
  const shifted = structuredClone(sample.report);
  shifted.structural_hp_changes[0].time_us++;
  assert.throws(() => createReplay(sample.request, shifted), /matching Blood hit/);

  const { compiled } = engine.compileSource(`options duration=10 crit=fixed;
    fadia char lvl=80/80 awakening=0 talent=1 start_cycle=100;
    daffodil char lvl=80/80 awakening=0 talent=1;
    target hp=1000000 def=1080 resist%=0.9; active fadia; daffodil swap; wait_until(10);`);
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
  // A report may already include a time-zero hit in its initial receipt prefix.
  const withInitialHit = structuredClone(report);
  const hit = withInitialHit.hit_receipts[0];
  assert.equal(hit.time_us, 0);
  for (const frame of withInitialHit.state_timeline) {
    if (frame.hits_end) break;
    frame.hits_end = 1;
  }
  const replay = createReplay(request, withInitialHit);
  const initial = replay.stateAt(0, 0);
  assert.equal(initial.damage, hit.rounded_damage);
  assert.equal(replay.stateAt(replay.horizon).damage, report.total_damage_dealt);
  assert.deepEqual(replay.stateAt(0, 0), initial);

  const stacked = {
    stacks: 3,
    duration: { kind: 'timed', expires_at_us: 1000, duration_us: 1000 },
  };
  const decay = { decay_policy: 'one_by_one' };
  const current = buffAt(stacked, decay, 2100);
  assert.equal(current.stacks, 1);
  assert.equal(current.duration.expires_at_us, 3000);
  assert.equal(buffAt(stacked, decay, 3000), undefined);
  assert.equal(stacked.stacks, 3);
  assert.ok((report.buff_catalog?.length ?? 0) > 0);
  const badBuffCatalog = structuredClone(report);
  badBuffCatalog.buff_catalog[0].id = '';
  assert.throws(() => createReplay(request, badBuffCatalog), /buff_catalog contains invalid/);
  const invalid = structuredClone(report);
  const definition = invalid.buff_catalog[0];
  definition.stat_modifiers = { damage_bonus: '1/0' };
  assert.throws(() => createReplay(request, invalid), /fraction/);
  definition.stat_modifiers = report.buff_catalog[0].stat_modifiers;
  definition.recipient = { type: 'specific_actor', target: request.actors.length };
  assert.throws(() => createReplay(request, invalid), /buff_catalog contains invalid/);
  definition.recipient = report.buff_catalog[0].recipient;
  const inspection = invalid.state_timeline[0].inspection[0];
  for (const counters of [['1/1'], { count: '-1/2' }, { count: `1/${1n << 4096n}` }]) {
    inspection.counters = counters;
    assert.throws(() => createReplay(request, invalid), /inspection counter/);
  }
  inspection.counters = { count: `1/${1n << 4095n}` };
  assert.doesNotThrow(() => createReplay(request, invalid));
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

export function checkCastGroups(presetId, report, events, hits) {
  const metadata = (e) => report.metadata_catalog[e.hit.metadata_id];
  if (presetId === 'hotori-blossom') {
    const skill = 'GA_Female046_Skill';
    const dispatch = report.trace.find(
      (t) => t.event_kind === 'hotori_replay_dispatch' && t.data.ability_id === skill,
    );
    const first = hits.find((e) => metadata(e).action.ability_id === skill);
    const both = hits.filter(
      (e) =>
        e.hit.command_index === first.hit.command_index && metadata(e).action.ability_id === skill,
    );
    const original = both.filter((e) => e.time < dispatch.time_us);
    const playback = both.filter((e) => e.time >= dispatch.time_us);
    assert.deepEqual([original.length, playback.length], [5, 5]);
    for (const group of [original, playback]) {
      assert.deepEqual(castHits(events, report, group.at(-1)), group);
    }
  }
  if (presetId === 'blackbird-nova') {
    const novas = hits.filter(
      (e) => metadata(e).packet.damage_effect_id === 'ntesim.reaction.nova',
    );
    assert.equal(novas[0].hit.command_index, novas[1].hit.command_index);
    for (const e of novas.slice(0, 2)) assert.deepEqual(castHits(events, report, e), [e]);
  }
}

export function checkStudioReplayValidation(presetId, execution) {
  if (presetId === 'zankou-break') {
    const invalid = structuredClone(execution.report);
    const target = invalid.state_timeline[0].targets[0];
    delete target.break_state.gauge;
    assert.throws(() => createReplay(execution.request, invalid), /fraction/);
    target.break_state.gauge = '31/1';
    assert.throws(() => createReplay(execution.request, invalid), /Break gauge/);
  }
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
  if (presetId === 'baicang-scorch') {
    const missingOrigin = structuredClone(execution.report);
    const supportBreak = missingOrigin.hit_receipts.find(
      (hit) => hit.break_contribution && hit.switch_origin?.kind === 'support',
    );
    assert.ok(supportBreak, 'Support damage must reach Break');
    delete supportBreak.switch_origin;
    assert.throws(
      () => createReplay(execution.request, missingOrigin),
      /Hit receipt command identity differs/,
    );
  }
}

export function checkSharedSwitch({ request, report }, playback) {
  const commands = (ability) =>
    report.action_metadata_ledger
      .filter((entry) => entry.ability_id === ability)
      .flatMap((entry) => entry.command_indices);
  const melee = new Set(commands('GA_Daffodill_Melee'));
  const shared = commands('GA_Daffodill_QTE').find((index) => melee.has(index));
  assert.ok(shared !== undefined, 'Daffodil must use Support and entry on one switch');
  const reversed = createReplay(request, {
    ...report,
    action_metadata_ledger: report.action_metadata_ledger.toReversed(),
  });
  for (const model of [playback, reversed]) {
    const switchCasts = model.events.filter((event) => event.admitted?.command_index === shared);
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
    (entry) => entry.ability_id === 'GA_Daffodill_QTE' && entry.command_indices.includes(shared),
  );
  qte.command_indices.push(shared);
  assert.throws(
    () => createReplay(request, conflicting),
    /Missing admitted energy cost observation/,
  );
  qte.command_indices.pop();
  const other = structuredClone(conflicting.metadata_catalog[qte.metadata_id]);
  other.action.input_role = 'other';
  conflicting.action_metadata_ledger.push({
    ...qte,
    command_indices: [shared],
    metadata_id: conflicting.metadata_catalog.push(other) - 1,
  });
  assert.throws(() => createReplay(request, conflicting), /Conflicting admitted action/);
}

export function checkInputActions(execution, model) {
  for (const input of execution.report.player_input_receipts ?? []) {
    const matches = model.events.filter(
      (e) => e.actionCommand === input.command_index && e.owner === input.actor_index,
    );
    assert.equal(matches.length, 1, input.input);
    const [event] = matches;
    assert.equal(event.time, input.time_us);
    assert.equal(logCategory(event), 'actions');
    assert.deepEqual(
      eventLocation(execution, event),
      execution.action_locations[input.command_index],
    );
    const actor = model.stateAt(event.time, event.index + 1).actors[input.actor_index];
    assert.equal(actor.lastAction, event);
  }
}

export function checkNanallyRemoval(engine) {
  const { request, report } = engine.runSourceSample({
    compiled: engine.compileSource(`
      options stop=victory crit=fixed;
      nanally char lvl=80/80 awakening=0 talent=1;
      target hp=100000000 def=0 resist%=0;
      active nanally;
      nanally skill; wait(3s); nanally skill;
    `).compiled,
    seed: 42,
  });
  createReplay(request, report);
  const orphanCost = structuredClone(report);
  const utility = orphanCost.trace.find((event) => event.event_kind === 'utility_ability');
  assert.ok(utility, 'Nanally removal must reach a utility admission');
  utility.event_kind = 'not_an_admission';
  assert.throws(() => createReplay(request, orphanCost), /Energy cost outside action admission/);
}

export function checkJumpControl(engine) {
  const jump = engine.runSourceSample({
    compiled: engine.compileSource(
      `options stop=victory seed=42 crit=fixed;
    mint char lvl=80/80 awakening=0 talent=1;
    target hp=100000000 def=0 resist%=0; active mint; mint jump;`,
    ).compiled,
    seed: 42,
  });
  assert.equal(jump.report.player_input_receipts[0].input, 'jump');
  const jumpReplay = createReplay(jump.request, jump.report);
  checkInputActions(jump, jumpReplay);
  assert.equal(jumpReplay.events.find((event) => event.kind === 'jump').action, 'Jump');
  assert.ok(!jumpReplay.events.some((event) => event.admitted));
}
