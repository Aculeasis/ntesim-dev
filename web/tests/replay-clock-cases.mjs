import assert from 'node:assert/strict';
import { createReplay } from '../src/domain/replay/model.ts';
import { ClockIndex } from '../src/domain/reports/clocks.ts';
import { activeTimers, effects } from '../src/features/playback/inspection.ts';
import { readFileSync } from 'node:fs';

export function checkReplayClocks(engine, report) {
  function replay(source) {
    const { compiled } = engine.compileSource(source);
    const result = engine.runSourceSample({ compiled, seed: 42 });
    return createReplay(result.request, result.report);
  }
  const adler = replay(`options iteration=1 duration=32 crit=fixed;
    adler char lvl=80/80 awakening=6 talent=1,1,1 qte=1;
    target hp=100000000 def=0 resist%=0;
    incoming adler at=20 damage=1000; active adler; adler skill; wait_until(32);`);
  const hp = adler.stateAt(0, 0).native.actors[0].hp;
  const gap = adler.inspectedState(adler.stateAt(15_000_000));
  assert.equal(gap.last.kind, 'actor_shield_expired');
  assert.equal(gap.time, 15_000_000);
  assert.equal(gap.native.actors[0].hp, hp);
  assert.equal(adler.stateAt(20_000_000).native.actors[0].hp, hp - 1000);
  const stopped = replay(`options iteration=1 stop=victory crit=fixed
    stamina_capacity=40 initial_stamina=30 stamina_use_efficiency%=1 stamina_recovery_rate=5;
    adler char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
    hotori char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=120;
    target hp=1000000000 def=0 resist%=0 break_gauge=1 max_break_gauge=30 broken_duration=10;
    active adler; adler skill; wait_until(2); adler dash; hotori burst;`);
  const end = stopped.report.absolute_elapsed_us;
  const previous = stopped.report.state_timeline.at(-2);
  assert.ok(previous.time_us < end);
  assert.equal(stopped.clocks.relativeAt(previous.time_us), stopped.report.relative_elapsed_us);
  assert.ok(stopped.report.final_actor_states[1].active_shields[0].expires_at_us > end);
  assert.ok(stopped.report.final_target_states[0].break_state.broken_until_us > end);
  for (const delta of [-1, 1]) {
    const shield = structuredClone(stopped.report);
    shield.final_actor_states[1].active_shields[0].expires_at_us += delta;
    assert.throws(() => createReplay(stopped.request, shield), /Folded timeline shields/);
    const broken = structuredClone(stopped.report);
    broken.final_target_states[0].break_state.broken_until_us += delta;
    assert.throws(() => createReplay(stopped.request, broken), /Folded timeline target/);
    const stamina = structuredClone(stopped.report);
    stamina.combat_stamina.recovery_ready_at_us += delta;
    stamina.state_timeline.at(-1).stamina.recovery_ready_at_us += delta;
    assert.throws(() => createReplay(stopped.request, stamina), /stamina/i);
  }
  const mint = replay(`options iteration=1 stop=victory crit=fixed;
    mint char lvl=80/80 awakening=5 talent=1,1,1 qte=1;
    target hp=100000000 def=0 resist%=0;
    active mint; mint skill; wait_until(15); mint attack;`);
  assert.equal(effects(mint, mint.stateAt(2_000_000), 0, false).expired, false);
  assert.equal(effects(mint, mint.stateAt(8_000_000), 0, false).expired, true);
  const dash = replay(
    readFileSync(new URL('../../examples/stamina-dodge-cycles.nte', import.meta.url), 'utf8'),
  );
  assert.deepEqual(activeTimers(dash, dash.stateAt(100_000), null), [
    { key: 'stamina_recovery', remainingUs: 1_900_000 },
  ]);
  for (const current of ['-1/1', '41/1']) {
    const invalid = structuredClone(dash.report);
    invalid.state_timeline.find((f) => f.boundary.kind === 'event' && f.stamina).stamina.current =
      current;
    assert.throws(() => createReplay(dash.request, invalid), /Invalid stamina/);
  }
  const pause = (generation, kind, start, end) => ({
    owner: { owner: 0, generation },
    kind,
    start_absolute_us: start,
    end_absolute_us: end,
  });
  const stoppedClocks = new ClockIndex({
    ...report,
    absolute_elapsed_us: 50_000_000,
    relative_elapsed_us: 40_000_000,
    absolute_limit_us: 60_000_000,
    timer_bindings: { 0: 'Explicit presentation fixture' },
    timer_pauses: [pause(1, 'active_stop', 35_000_000, 45_000_000)],
  });
  const incomingSource = `options duration=3 iteration=1 crit=fixed;
  mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=100;
  target hp=100000000 def=0 resist%=0;
  incoming mint at=1 damage=1;
  incoming mint at=4 damage=1;
  active mint; mint burst; wait(10);`;
  const incomingCompiled = engine.compileSource(incomingSource).compiled;
  assert.ok(incomingCompiled);
  const incomingExecution = engine.runSourceSample({ compiled: incomingCompiled, seed: 42 });
  assert.equal(incomingExecution.report.execution_completed, true);
  const incomingClocks = new ClockIndex(incomingExecution.report);
  assert.equal(incomingExecution.report.incoming_damage_receipts.length, 1);
  const incomingReceipt = incomingExecution.report.incoming_damage_receipts[0];
  assert.ok(incomingReceipt.time_us > 1_000_000);
  assert.equal(incomingClocks.relativeAt(incomingReceipt.time_us), 1_000_000);
  assert.ok(incomingExecution.report.absolute_elapsed_us > 4_000_000);
  createReplay(incomingExecution.request, incomingExecution.report);
  const earlyIncoming = structuredClone(incomingExecution.report);
  earlyIncoming.incoming_damage_receipts[0].time_us = 1_000_000;
  assert.throws(
    () => createReplay(incomingExecution.request, earlyIncoming),
    /Incoming damage receipt/,
  );
  const shared = replay(`options duration=2 iteration=1 crit=fixed;
    mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
    fadia char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
    zero char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
    target lvl=80 hp=100000000 def=0 resist%=0;
    incoming mint at=500ms damage=1000 source=t0 basis=before_defense;
    incoming mint at=1s damage=1000;
    active mint; wait(2);`);
  const [mitigated, direct] = shared.report.incoming_damage_receipts;
  assert.ok(mitigated.delivered_damage < 1000);
  assert.equal(mitigated.redirected[0].actor_index, 1);
  assert.equal(direct.redirected[0].delivered_damage, 500);
  for (const corrupt of [
    (hit) => hit.defense_mitigation.source_level++,
    (hit) => hit.redirected[0].delivered_damage++,
    (hit) => (hit.redirected[0].actor_index = hit.actor_index),
    (hit) => (hit.redirected[0].actor_index = 2),
    (hit) => (hit.redirected[0].defense_mitigation = hit.defense_mitigation),
    (hit) => hit.redirected.pop(),
  ]) {
    const invalid = structuredClone(shared.report);
    corrupt(invalid.incoming_damage_receipts[0]);
    assert.throws(() => createReplay(shared.request, invalid), /incoming damage/i);
  }
  const chain = replay(`options stop=victory iteration=1 crit=fixed;
    baicang char lvl=80/80 awakening=6 talent=1,1,1 qte=1 start_energy=120;
    fadia char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
    target hp=105674 max_hp=1000000 def=0 resist%=0 boss=false;
    incoming fadia at=3 damage=50;
    active baicang; baicang burst; fadia swap; fadia skill; wait_until(8);`);
  const hits = chain.report.hit_receipts;
  const [transfer, finish] = hits.slice(-2);
  assert.equal(transfer.time_us, finish.time_us);
  assert.equal(transfer.actor_index, 1);
  assert.equal(finish.actor_index, 0);
  assert.deepEqual(chain.report.autonomous_events[finish.autonomous_event_index].trigger, {
    kind: 'settled_hit',
    hit_index: hits.length - 2,
  });
  assert.equal(chain.stateAt(finish.time_us).targets[0].hp, 0);
  for (const cursor of [38_000_000, 41_000_000, 38_000_000]) {
    assert.equal(stoppedClocks.relativeAt(cursor), 35_000_000);
    assert.equal(stoppedClocks.objectAt(cursor), cursor);
    // Broken and shields use the frame's absolute projection while world time is paused.
    assert.equal(
      stoppedClocks.projectedRemaining({ kind: 'world' }, 39_000_000, 34_000_000, cursor),
      4_000_000,
    );
    assert.equal(
      stoppedClocks.elapsedAt({ kind: 'world' }, cursor) - stoppedClocks.relativeAt(35_000_000),
      0,
    );
  }
  assert.equal(stoppedClocks.relativeAt(46_000_000), 36_000_000);
  assert.equal(stoppedClocks.relativeAt(50_000_000), 40_000_000);
  assert.equal(stoppedClocks.absoluteAt(34_999_999), 34_999_999);
  assert.equal(stoppedClocks.absoluteAt(35_000_000), 45_000_000);
  assert.equal(stoppedClocks.absoluteAt(35_250_000), 45_250_000);
  const interrupted = {
    ...report,
    absolute_elapsed_us: 12,
    relative_elapsed_us: 3,
    timer_bindings: { 0: 'Explicit presentation fixture' },
    timer_pauses: [
      pause(1, 'cinematic', 0, 3),
      pause(2, 'active_stop', 2, 6),
      pause(3, 'cinematic', 6, 8),
      pause(4, 'cinematic', 11, 12),
    ],
  };
  const merged = new ClockIndex(interrupted);
  const context = { owner: 0, generation: 1 };
  for (const domain of [
    { kind: 'action', context, advance_during_active_stop: false },
    { kind: 'continuing_action', context },
  ]) {
    assert.throws(() => merged.elapsedAt(domain, 5), /native action-clock/);
  }
  assert.equal(merged.absoluteAt(0), 8);
  assert.equal(merged.absoluteAt(2), 10);
  assert.equal(merged.absoluteAt(3), 12);
  const allPaused = new ClockIndex({
    ...interrupted,
    absolute_elapsed_us: 8,
    relative_elapsed_us: 0,
    game_dps_computed: false,
    dps_unavailable_reason: 'zero_relative_duration',
    timer_pauses: interrupted.timer_pauses.slice(0, 3),
  });
  assert.equal(allPaused.absoluteAt(0), 8);
  for (const edit of [
    (value) => {
      value.relative_elapsed_us++;
    },
    (value) => {
      value.timer_pauses[0].end_absolute_us = value.absolute_elapsed_us + 1;
    },
    (value) => {
      delete value.clock_contract;
    },
    (value) => {
      value.timer_bindings = {};
    },
  ]) {
    const value = structuredClone(report);
    if (value.timer_pauses.length === 0) value.timer_pauses.push(pause(99, 'cinematic', 0, 1));
    edit(value);
    assert.throws(() => new ClockIndex(value), /clock|pause|duration/i);
  }
}
