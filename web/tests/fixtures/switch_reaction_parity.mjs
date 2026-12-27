import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { assertNativeParity } from '../native-suite.mjs';
import { createReplay } from '../../src/domain/replay/model.ts';
import { continuingEquipmentSources, copyForReceiptEdit } from './equipment_scenarios.mjs';
import { verifyImplicitSupportParity } from './implicit_support_parity.mjs';

export function equippedCycleSources(tier) {
  const example = (name) =>
    readFileSync(new URL(`../../../examples/${name}.nte`, import.meta.url), 'utf8').replace(
      'refine=1',
      `refine=${tier}`,
    );
  const suppression = readFileSync(
    new URL('../../../examples/sakiri-suppression-cycles.nte', import.meta.url),
    'utf8',
  );
  const goodBoyControl = example('good-boy-control-cycles');
  const goodBoy = example('good-boy-energy-cycles');
  const mamen = example('contemplative-cat-cycles');
  const mindRoyale = example('mind-royale-energy-cycles');
  const koinobori = example('koinobori-shield-cycles');
  const kite = example('kite-marked-cycles');
  const film = example('film-break-cycles');
  const silentGarden = example('silent-garden-cycles');
  const nakupeda = example('nakupeda-support-cycles');
  const oraora = example('oraora-puncher-cycles');
  const prism = example('prism-gravitide-cycles');
  const snowman = example('snowman-blessing-cycles');
  const spider = example('spider-knowledge-cycles');
  const thiefCandy = example('thief-candy-dodge-cycles');
  const tigerTally = example('tiger-tally-cycles');
  const marchingTime = example('marching-beyond-time-cycles');
  const beHappy = example('be-happy-defeat-cycles');
  const whale = example('whale-break-defeat-cycles');
  const worldrain = example('worldrain-cycle-intensity');
  const jiuyuanPact = example('jiuyuan-natural-pact-cycles');
  const realityRefuge = example('reality-refuge-cycles');
  const zero = example('zero-support-cycles');
  const bopu = example('bopu-support-cycles');
  const bitgame = example('bitgame-hootie-cycles');
  const ace = example('haniel-ace-ensemble');
  const castle = example('castle-healing-cycles');
  const door = example('wrong-gate-healing-cycles');
  const voyager = example('gold-record-support-cycles');
  const catSupport = example('nanally-cat-support');
  return [
    goodBoyControl,
    ...(tier === 1 ? [suppression] : []),
    goodBoy,
    mamen,
    mindRoyale,
    koinobori,
    kite,
    film,
    ...continuingEquipmentSources(tier),
    silentGarden,
    nakupeda,
    oraora,
    prism,
    snowman,
    spider,
    thiefCandy,
    tigerTally,
    tigerTally.replace('boss=true', 'boss=false'),
    marchingTime,
    beHappy,
    beHappy.replace('target hp=2 ', 'target hp=22269 '),
    whale,
    whale.replaceAll(' break_gauge=1/2 max_break_gauge=1 broken_duration=6', ''),
    worldrain,
    realityRefuge,
    realityRefuge.replace('awakening=0 talent=1', 'awakening=[2] talent=8,1,1,1'),
    ...(tier === 1 ? [jiuyuanPact] : []),
    worldrain.replace('wait_until(33)', 'wait_until(41.65)'),
    voyager,
    catSupport,
    voyager.replace(
      'nanally char lvl=80/80 awakening=0 talent=1',
      'nanally char lvl=80/80 awakening=3 talent=1,8,10,1',
    ),
    door,
    door.replace('awakening=0 talent=1', 'awakening=[3] talent=1,8,10,1'),
    castle,
    ace,
    bitgame,
    bitgame.replace('awakening=0 talent=1', 'awakening=4 talent=1,8,10,1'),
    bopu,
    bopu.replace(
      'sakiri char lvl=80/80 awakening=0 talent=1',
      'sakiri char lvl=80/80 awakening=3 talent=1,8,1,1',
    ),
    zero,
    zero.replace(
      'zero char lvl=80/80 awakening=0 talent=1',
      'zero char lvl=80/80 awakening=5 talent=1,8,1,1',
    ),
    `options iteration=1 duration=14 crit=fixed;
    lacrimosa char lvl=80/80 awakening=0 talent=1 start_cycle=100;
    blackbird char lvl=80/80 awakening=0 talent=1 start_cycle=100;
    blackbird add weapon=fork_twinbirds refine=${tier};
    target hp=100000000 def=1080 resist%=0;
    active lacrimosa; blackbird swap; wait(3); lacrimosa swap; wait(.duration);`,
    `options iteration=1 duration=30 crit=fixed;
    blackbird char lvl=80/80 awakening=0 talent=1 start_cycle=100;
    blackbird add weapon=fork_twinbirds refine=${tier};
    blackbird add cartridge=devilsbloodcurse count=4;
    hathor char lvl=80/80 awakening=0 talent=1 start_cycle=100;
    target hp=100000000 def=1080 resist%=0;
    active blackbird; hathor swap; wait(3); blackbird swap;
    blackbird attack; wait(12); blackbird attack; wait(.duration);`,
  ];
}

export function reactionSetSources() {
  return ['blackbird', 'adler']
    .map(
      (other) => `options iteration=1 duration=40 crit=fixed;
      lacrimosa char lvl=80/80 awakening=0 talent=1 start_cycle=100;
      lacrimosa add cartridge=diabolos count=4;
      ${other} char lvl=80/80 awakening=0 talent=1 start_cycle=100;
      target hp=100000000 def=1080 resist%=0.2;
      active lacrimosa; ${other} swap; wait(3); lacrimosa swap;
      lacrimosa attack; wait(20); lacrimosa attack; wait(.duration);`,
    )
    .concat([
      `options iteration=1 duration=40 crit=fixed;
      mint char lvl=80/80 awakening=0 talent=1;
      sakiri char lvl=80/80 awakening=0 talent=1;
      target hp=100000000 def=1080 resist%=0;
      active mint; sakiri swap; wait(0.9); mint swap;
      wait(14.1); sakiri swap; wait(0.9); mint swap;
      wait(14.1); sakiri swap; wait(0.6); wait(.duration);`,
      `options iteration=1 duration=40 crit=fixed;
      mint char lvl=80/80 awakening=0 talent=1 start_cycle=100;
      mint add cartridge=streetboxer count=4;
      zero char lvl=80/80 awakening=0 talent=1 start_cycle=100;
      hathor char lvl=80/80 awakening=0 talent=1 start_cycle=100;
      blackbird char lvl=80/80 awakening=0 talent=1 start_cycle=100;
      target hp=100000000 def=1080 resist%=0;
      active mint; zero swap; wait(3); hathor swap;
      wait(3); blackbird swap; wait(3); hathor swap;
      wait(3); mint swap; mint attack; wait(17); mint attack; wait(.duration);`,
      `options iteration=1 duration=15 crit=fixed;
      lacrimosa char lvl=80/80 awakening=0 talent=1 start_cycle=100;
      blackbird char lvl=80/80 awakening=0 talent=1 start_cycle=100;
      blackbird add weapon=fork_twinbirds refine=3;
      zankou char lvl=80/80 awakening=0 talent=1;
      target hp=100000000 def=1080 resist%=0;
      active lacrimosa; blackbird swap; wait(3); lacrimosa swap; wait(.duration);`,
      `options iteration=1 duration=40 crit=fixed;
      zankou char lvl=80/80 awakening=0 talent=1 start_cycle=40;
      lacrimosa char lvl=80/80 awakening=0 talent=1;
      target hp=100000000 def=1080 resist%=0;
      active zankou; lacrimosa swap; wait(3); zankou swap;
      wait(31); lacrimosa swap; wait(.duration);`,
      `options iteration=1 duration=45 crit=fixed;
      adler char lvl=80/80 awakening=0 talent=1 start_cycle=100;
      lacrimosa char lvl=80/80 awakening=0 talent=1 start_cycle=100;
      zankou char lvl=80/80 awakening=0 talent=1;
      target hp=100000000 def=1080 resist%=0;
      active adler; adler skill; lacrimosa swap; wait(.adler.skill.cd); adler swap; adler skill; wait(.duration);`,
    ]);
}

export function verifyReplacementReplay(request, report) {
  const grouped = report.hit_receipts.findIndex((hit) => hit.energy_group_id);
  if (grouped >= 0) {
    const invalid = copyForReceiptEdit(report, 'hit_receipts', grouped);
    invalid.hit_receipts[grouped].energy_group_id = 'packet:invalid';
    assert.throws(() => createReplay(request, invalid), /energy-group identity/);
  }
  const index = report.hit_receipts.findIndex(
    (hit) => hit.switch_origin?.kind === 'esper_cycle_replacement',
  );
  if (index < 0) return;
  const cyclic = copyForReceiptEdit(report, 'hit_receipts', index);
  cyclic.hit_receipts[index].switch_origin.trigger_hit_index = index;
  assert.throws(() => createReplay(request, cyclic), /earlier hit link/);
  const wrongOwner = copyForReceiptEdit(report, 'hit_receipts', index);
  wrongOwner.hit_receipts[index].switch_origin.owner_actor_index = request.actors.length;
  assert.throws(() => createReplay(request, wrongOwner), /initiating participants/);
  const missing = copyForReceiptEdit(report, 'hit_receipts', index);
  delete missing.hit_receipts[index].switch_origin;
  assert.throws(() => createReplay(request, missing), /command identity/);
}

export async function verifySwitchReactionParity({ engine, simulate }) {
  await verifyImplicitSupportParity({ engine, simulate });
  const nativeCases = [];
  const swap = (timestamp_us, target_actor_index) => ({
    kind: 'switch_actor',
    timestamp_us,
    target_actor_index,
    cooldown_us: 0,
  });
  const scenarios = [
    ['mint', 'sakiri', 2, 'support'],
    ['zero', 'mint', 12, 'blossom'],
    ['sakiri', 'lacrimosa', 20, 'scorch'],
    ['sakiri', 'lacrimosa', 20, 'partial-policy'],
    ['lacrimosa', 'aurelia', 8.2, 'nova'], // include the second Nova generation-end at8.1s
  ];
  for (const [first, second, duration, kind] of scenarios) {
    const { request: scenario } =
      engine.compileScript(`options iteration=1 duration=${duration} crit=fixed;
      ${first} char lvl=80/80 awakening=0 talent=1 start_cycle=100;
      ${second} char lvl=80/80 awakening=0 talent=1 start_cycle=100;
      target hp=100000000 def=1080 resist%=0.2;
      active ${first}; wait(1);`);
    scenario.actions = [swap(0, 1)];
    if (kind !== 'support' && kind !== 'blossom') {
      scenario.actions.push(swap(3000000, 0));
    }
    if (kind === 'partial-policy') {
      scenario.stochastic_crit = {
        roll_policy: 'independent_per_target_hit_v1',
        eligible_effects: { [scenario.actors[1].character_id]: ['*'] },
        actor_sequences: { [scenario.actors[1].character_id]: 999 },
      };
    }
    for (const seed of [0, 42]) {
      const request = { ...scenario, seed };
      const report = await simulate(request);
      assert.ok(report.success && report.execution_completed && report.invariants_passed, kind);
      nativeCases.push({ request, report });
      const followupIndex = report.hit_receipts.findIndex(
        (hit) => hit.parent_hit_index !== undefined,
      );
      if (kind === 'support')
        assert.ok(followupIndex >= 0, 'Native Hexed follow-up retains its actual damage parent.');
      if (followupIndex >= 0) {
        const wrongParent = copyForReceiptEdit(report, 'hit_receipts', followupIndex);
        wrongParent.hit_receipts[followupIndex].parent_hit_index = followupIndex;
        assert.throws(() => createReplay(request, wrongParent), /parent/);
      }
      const replay = createReplay(request, report);
      assert.equal(replay.stateAt(report.absolute_elapsed_us).hits, report.hits_settled);
      for (const event of replay.events.filter((event) => event.hit)) {
        const frame = report.state_timeline[event.frameIndex];
        const previous = report.state_timeline[event.frameIndex - 1];
        const hitIndex = report.hit_receipts.indexOf(event.hit);
        assert.ok(
          hitIndex >= previous.hits_end && hitIndex < frame.hits_end,
          'Each engine hit retains its native settlement frame and exact receipt identity.',
        );
      }
      for (const hit of report.hit_receipts) {
        assert.ok(
          hit.switch_origin || hit.autonomous_event_index !== undefined,
          'Switch consequences carry an explicit switch or autonomous origin.',
        );
      }
      const missingOrigin = copyForReceiptEdit(report, 'hit_receipts', 0);
      delete missingOrigin.hit_receipts[0].switch_origin;
      assert.throws(() => createReplay(request, missingOrigin), /command identity/);
      const wrongParticipant = copyForReceiptEdit(report, 'hit_receipts', 0);
      wrongParticipant.hit_receipts[0].switch_origin.incoming_actor_index = 0;
      assert.throws(() => createReplay(request, wrongParticipant), /initiating participants/);
      if (kind === 'support') {
        const missingAdmissionOrigin = copyForReceiptEdit(report, 'action_metadata_ledger', 0);
        delete missingAdmissionOrigin.action_metadata_ledger[0].switch_origin;
        assert.throws(() => createReplay(request, missingAdmissionOrigin), /command identity/);
        const wrongCost = structuredClone(report);
        wrongCost.trace.find((event) => event.event_kind === 'invoke_ability').energy_change
          .spent++;
        assert.throws(() => createReplay(request, wrongCost), /energy cost receipt/);
      }
      if (report.reaction_rng) {
        const wrongSeed = structuredClone(report);
        wrongSeed.reaction_rng.seed++;
        assert.throws(() => createReplay(request, wrongSeed), /RNG audit header/);
      }
      if (report.final_target_states[0].statuses?.length) {
        const wrongOwner = copyForReceiptEdit(report, 'final_target_states', 0);
        wrongOwner.final_target_states[0].statuses[0].source_actor_index = request.actors.length;
        assert.throws(() => createReplay(request, wrongOwner), /target status receipt/);
      }
    }
  }
  assertNativeParity(nativeCases);
}
