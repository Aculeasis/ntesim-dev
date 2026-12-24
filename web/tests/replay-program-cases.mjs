import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createReplay } from '../src/domain/replay/model.ts';

function sample(engine, source) {
  const { compiled } = engine.compileSource(source);
  return engine.runSourceSample({ compiled, seed: 42 });
}

function branch(request, timestamp_us, condition) {
  return {
    timestamp_us,
    after_action_index: request.actions.length,
    condition,
    wait_if_below_us: 1,
    wait_otherwise_us: 1,
    source_line: 1,
    source_column: 1,
  };
}

function checkPartialCritPolicy(engine) {
  const { request } = sample(
    engine,
    `options duration=5 strict=false iteration=1 seed=42;
    mint char lvl=80/80 awakening=0 talent=1; mint add stats cr%=1.05;
    zero char lvl=80/80 awakening=0 talent=1;
    target hp=100000000 def=0 resist%=0;
    active mint; mint skill; wait(2); zero skill; wait(5);`,
  );
  const { eligible_effects, actor_sequences } = request.stochastic_crit;
  const excluded = request.actors[1].character_id;
  delete eligible_effects[excluded];
  const sequence = actor_sequences[excluded];
  delete actor_sequences[excluded];
  const report = engine.simulateGame(request);
  assert.ok(report.success && report.hit_receipts.some((hit) => hit.actor_index === 1));
  assert.equal(report.crit_overcap[0].over_hits, 2);
  assert.equal(report.crit_overcap[1].eligible_hits, 0);
  createReplay(request, report);

  actor_sequences[excluded] = sequence;
  assert.throws(() => createReplay(request, report), /CRIT Rate/);
  for (const effects of [null, '*', [], [''], [42]]) {
    eligible_effects[excluded] = effects;
    assert.throws(() => createReplay(request, report), /CRIT Rate/);
  }
}

export function checkReplayPrograms(engine) {
  checkPartialCritPolicy(engine);
  checkShiftedSchedule(engine);
  const rotation = `options stop=victory crit=fixed;
    iroi char lvl=80/80 awakening=0 talent=8 start_energy=100 start_moon=100;
    mint char lvl=80/80 awakening=0 talent=8 start_hp%=0.01;
    target hp=100000000 def=0 resist%=0; active iroi;
    iroi skill[hold=400ms]; wait_until(2); iroi burst; wait(1);
    set iroi.res.cycle=0; mint swap; wait_until(18504747us);`;
  const failed = sample(engine, rotation + ' mint skill;');
  assert.equal(failed.report.rejected_action.actor_index, 0);
  createReplay(failed.request, failed.report);
  const invalid = structuredClone(failed.report);
  invalid.rejected_action.actor_index = 1;
  assert.throws(() => createReplay(failed.request, invalid), /Invalid rejected action identity/);
  invalid.final_buff_state.active_actor_index = invalid.state_timeline.at(-1).active_actor_index =
    1;
  assert.throws(() => createReplay(failed.request, invalid));

  const { request, report } = sample(engine, rotation + ' wait(2);');
  const replay = createReplay(request, report);
  assert.equal(replay.stateAt(18_504_746).active, 1);
  assert.equal(replay.stateAt(18_504_747).active, 0);
  assert.deepEqual(replay.segments.at(-1), { slot: 0, start: 18_504_747, end: replay.horizon });
  const shifted = structuredClone(report);
  shifted.field_times[1].relative++;
  assert.throws(() => createReplay(request, shifted), /Field durations/);
  const program = {
    request,
    branches: [branch(request, 19_000_000, { kind: 'active_actor_energy_below', threshold: 1 })],
    energy_waits: [],
  };
  const observed = engine.simulateGameProgram(program);
  assert.equal(observed.live_branch_receipts[0].observer_actor_index, 0);
  createReplay(request, observed, program);

  const nova = sample(
    engine,
    `options duration=8 crit=fixed;
    fadia char lvl=80/80 awakening=0 talent=1 start_cycle=100;
    lacrimosa char lvl=80/80 awakening=0 talent=1;
    target hp=200000 def=1080 resist%=0.99; active fadia;
    lacrimosa swap; wait(.duration);`,
  );
  const hp = { kind: 'target_hp_below', target_index: 0, threshold: 190_000 };
  const atClamp = {
    request: nova.request,
    // Observe the HP transfer at Nova expiry, measured from Lacrimosa's QTE contact.
    branches: [branch(nova.request, 930_483 + 5_100_000, hp)],
    energy_waits: [],
  };
  const transfer = engine.simulateGameProgram(atClamp);
  const observation = transfer.live_branch_receipts[0];
  assert.equal(observation.observed_value, transfer.final_target_states[0].hp_current);
  createReplay(nova.request, transfer, atClamp);
  const stale = structuredClone(transfer);
  const before = stale.structural_hp_changes.find((c) => c.recipient.kind === 'target').hp_before;
  stale.live_branch_receipts[0].observed_value = before;
  stale.trace.find((event) => event.event_kind === 'live_branch').data.amount = before;
  assert.throws(() => createReplay(nova.request, stale, atClamp), /observation differs/i);
  const marker = transfer.trace.find((event) => event.event_kind === 'live_branch');
  observation.observer_actor_index = marker.active_actor = 0;
  assert.throws(() => createReplay(nova.request, transfer, atClamp), /observation/i);
}

function checkShiftedSchedule(engine) {
  const request = JSON.parse(
    readFileSync(new URL('../../examples/game-scenario.json', import.meta.url), 'utf8'),
  );
  Object.assign(request.actors[0], { initial_energy: 0, energy_capacity: 120, gear_procs: [] });
  const attack = {
    ...request.actions[0],
    damage_effect_id: 'GE_Player_Mint_Melee2_Damage_New',
    recovery_us: 0,
    hit_delay_us: 800_000,
  };
  request.actions = [
    attack,
    { kind: 'wait', timestamp_us: 500_000, duration_us: 0 },
    { ...attack, timestamp_us: 900_000, hit_delay_us: 0 },
  ];
  const condition = { kind: 'active_actor_energy_below', threshold: 0 };
  const first = {
    ...branch(request, 100_000, condition),
    after_action_index: 1,
    wait_if_below_us: 200_000,
    wait_otherwise_us: 100_000,
  };
  const second = {
    ...first,
    timestamp_us: 500_000,
    after_action_index: 2,
    wait_if_below_us: 100_000,
    wait_otherwise_us: 200_000,
  };
  const gate = {
    timestamp_us: 500_000,
    after_action_index: 2,
    actor_index: 0,
    energy_at_least: 1,
    source_line: 2,
    source_column: 1,
  };
  const program = { request, branches: [first, second], energy_waits: [gate] };
  const result = engine.simulateGameProgram(program);
  assert.equal(result.live_energy_wait_receipts[0].started_time_us, 400_000);
  assert.equal(result.live_branch_receipts[1].time_us, 800_000);
  assert.equal(result.hit_receipts.at(-1).time_us, 1_300_000);
  createReplay(request, result, program);
  const shifted = structuredClone(program);
  shifted.branches[1].timestamp_us = 800_000;
  assert.throws(() => createReplay(request, result, shifted), /branch/i);
  const reversed = structuredClone(result);
  const resume = reversed.trace.findIndex(
    (event) => event.event_kind === 'live_energy_wait_resumed',
  );
  const read = reversed.trace.findLastIndex((event) => event.event_kind === 'live_branch');
  [reversed.trace[resume], reversed.trace[read]] = [reversed.trace[read], reversed.trace[resume]];
  assert.throws(() => createReplay(request, reversed, program), /branch/i);

  // The resume at the endpoint settles, then the pending branch is clipped.
  request.relative_duration_us = 800_000;
  const clipped = engine.simulateGameProgram(program);
  assert.equal(clipped.execution_completed, true);
  assert.equal(clipped.live_branch_receipts.length, 1);
  assert.equal(clipped.live_energy_wait_receipts[0].resumed_time_us, 800_000);
  createReplay(request, clipped, program);

  // Victory can finish a started gate before its resume is ever processed.
  request.stop = 'victory';
  request.targets[0].hp_current = 1;
  const victory = engine.simulateGameProgram(program);
  assert.equal(victory.execution_completed, true);
  assert.equal(victory.live_energy_wait_receipts[0].resumed_time_us, null);
  createReplay(request, victory, program);
}
