import assert from 'node:assert/strict';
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

export function checkReplayPrograms(engine) {
  const rotation = `options stop=victory crit=fixed;
    iroi char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_energy=100 start_moon=100;
    mint char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_hp%=0.01;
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
    fadia char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_cycle=100;
    lacrimosa char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
    target hp=200000 def=1080 resist%=0.99; active fadia;
    lacrimosa swap; wait(.duration);`,
  );
  const hp = { kind: 'target_hp_below', target_index: 0, threshold: 190_000 };
  const atClamp = {
    request: nova.request,
    branches: [branch(nova.request, 5_100_000, hp)],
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
