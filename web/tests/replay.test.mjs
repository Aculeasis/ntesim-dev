import { wasmBytes } from './fixtures/wasm.ts';
import { effects, readable } from '../src/features/playback/inspection';
import { inspectDamage } from '../src/features/playback/inspectDamage';
import { damageFactors } from '../src/features/playback/damageFactors';
import {
  currentLogEvent,
  eventLogRows,
  logCaption,
  logCategory,
  logSearchText,
  logSlot,
} from '../src/features/playback/eventLogRows';
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { createReplay } from '../src/domain/replay/model.ts';
import { castHits, castDamage, verifyDamageInspection } from '../src/domain/replay/damage.ts';
import { compileNte, getPresetSource, editOptions, engine } from './native-compiler.ts';
import {
  checkCombatStats,
  checkFixedCritHits,
  checkPartialCharge,
  checkTimepieceCharge,
  stackedBars,
} from './render-helpers.tsx';
import { eventLocation } from '../src/domain/replay/source.ts';
import { applyActorDelta, applyBuffDiff } from '../src/domain/reports/timeline-fold.ts';
import { SCRIPT_PRESETS } from '../src/domain/presets';
import { checkReplayClocks } from './replay-clock-cases.mjs';
import { checkReplayPrograms } from './replay-program-cases.mjs';
import { checkReplayEffects } from './replay-effect-cases.mjs';
import {
  checkCastGroups,
  checkInputActions,
  checkJumpControl,
  checkNanallyRemoval,
  checkSharedSwitch,
  checkReplayMeters,
  checkReplayStateValidation,
  checkStudioReplayValidation,
} from './replay-state-cases.mjs';
const { NtesimWasm } = createRequire(import.meta.url)('../../crates/wasm/js/ntesim.js');
const wasm = await NtesimWasm.create(wasmBytes);

assert.equal(readable('cooldown:GA_Oneiroi_UltraSkill'), '3.8-Billion-Year Mirage');
assert.equal(readable('cooldown:GA_Edgar_UltraSkill'), "Finnegan's Wake");
checkReplayMeters(wasm, compileNte, engine);
checkReplayEffects(engine);

{
  const { compiled } = engine.compileSource(`
    options strict=false duration=9 swap_delay=200ms;
    shinku char lvl=80/80 awakening=[] talent=8;
    iroi char lvl=80/80 start_cycle=100 awakening=[] talent=8;
    hathor char lvl=80/80 awakening=[1] talent=8;
    hotori char lvl=80/80 start_cycle=100 start_energy=100 awakening=[] talent=8;
    target lvl=80 hp=1000000000 resist%=0.2 boss=true;
    active iroi;
    hotori swap; hathor swap; shinku swap; shinku attack:5; wait(.duration);
  `);
  const execution = engine.runSourceSample({ compiled, seed: 42 });
  checkTimepieceCharge(createReplay(execution.request, execution.report), execution);
}

let reports = 0;
for (const preset of ['s1', 's2', 's3'])
  for (const crit of ['fixed', 'random']) {
    const { compiled, diagnostics } = engine.compileSource(
      editOptions(getPresetSource(preset), { crit }),
    );
    assert.ok(compiled, `${preset}: ${diagnostics.map(({ message }) => message).join(', ')}`);
    for (const seed of [0, 42, 999]) {
      const { request } = engine.runSourceSample({ compiled, seed });
      const report = wasm.simulateGame(request),
        before = JSON.stringify(report);
      assert.ok(report.invariants_passed && report.execution_completed, report.halt_diagnostic);
      if (preset === 's1' && crit === 'random' && seed === 42) {
        assert.equal(request.relaxed_crit, undefined);
        const explicit = { ...request, relaxed_crit: false };
        const strict = wasm.simulateGame(explicit);
        assert.equal(strict.crit_overcap, undefined);
        assert.doesNotThrow(() => createReplay(explicit, strict));
        assert.throws(() => createReplay(explicit, { ...strict, crit_overcap: [] }), /CRIT Rate/);
      }
      if (reports === 0) {
        const hitWithPrimary = report.hit_receipts.find(
          (hit) => report.metadata_catalog?.[hit.metadata_id]?.action.primary_slot,
        );
        const action = report.metadata_catalog[hitWithPrimary.metadata_id].action;
        assert.equal(
          report.evidence_catalog[action.identity_evidence_id].table,
          'typed_character_actions',
        );
        for (const table of ['typed_unknown_actions', 'DT_SkillDamageData']) {
          const invalid = structuredClone(report);
          invalid.evidence_catalog[action.identity_evidence_id].table = table;
          assert.throws(() => createReplay({ ...request, seed }, invalid));
        }
        const missing = structuredClone(report);
        delete missing.state_timeline[0].inspection;
        assert.throws(() => createReplay({ ...request, seed }, missing), /combat inspection/);
        const badMetaId = structuredClone(report);
        badMetaId.hit_receipts[0].metadata_id = badMetaId.metadata_catalog.length;
        assert.throws(() => createReplay({ ...request, seed }, badMetaId), /metadata catalog/);
        const badEvidenceId = structuredClone(report);
        badEvidenceId.metadata_catalog[hitWithPrimary.metadata_id].action.identity_evidence_id =
          badEvidenceId.evidence_catalog.length;
        assert.throws(
          () => createReplay({ ...request, seed }, badEvidenceId),
          /evidence reference/,
        );
        const emptyIndices = structuredClone(report);
        emptyIndices.action_metadata_ledger[0].command_indices = [];
        assert.throws(
          () => createReplay({ ...request, seed }, emptyIndices),
          /at least one command index/,
        );
      }
      const replay = createReplay({ ...request, seed }, report),
        end = replay.stateAt(report.absolute_elapsed_us);
      assert.equal(replay.events.filter((e) => e.hit).length, report.hit_receipts.length);
      assert.equal(end.hits, report.hits_settled);
      assert.equal(end.damage, report.total_damage_dealt);
      for (const actual of report.final_actor_states) {
        const replayed = end.actors.find((a) => a.slot === actual.slot);
        for (const [key, field] of [
          ['energy', 'energy'],
          ['spent', 'spent_energy'],
          ['granted', 'granted_energy'],
          ['overflow', 'overflow_energy'],
        ])
          assert.equal(replayed[key], actual[field]);
      }
      assert.deepEqual(end.native.actors, report.final_actor_states);
      assert.deepEqual(end.native.targets, report.final_target_states);
      assert.deepEqual(end.native.buffs, report.final_buff_state.instances);
      assert.equal(end.native.healing_end, report.healing_receipts.length);
      for (const event of replay.events.filter((e) => e.kind === 'state_boundary')) {
        const boundary = replay.stateAt(event.time, event.index + 1);
        assert.equal(boundary.native.frameIndex, event.frameIndex);
        const entry = replay.events[event.index - 1];
        if (entry?.frameIndex === event.frameIndex) {
          const cursor = replay.cursorAt(entry.time, entry.index + 1);
          assert.equal(cursor.last.index, entry.index);
          const snapshot = cursor.snapshot;
          assert.equal(cursor.snapshot, snapshot);
          assert.equal(replay.inspectedState(snapshot).native.frameIndex, event.frameIndex);
          assert.equal(snapshot.native.frameIndex, event.frameIndex - 1);
        }
        const recorded = report.state_timeline[event.frameIndex];
        const beforeBoundary = replay.stateAt(event.time, event.index);
        assert.equal(beforeBoundary.native.frameIndex, event.frameIndex - 1);
        for (const entry of recorded.inspection ?? [])
          assert.deepEqual(boundary.native.inspection[entry.slot], entry);
        if (recorded.boundary.kind === 'event') {
          assert.equal(recorded.buffs, undefined);
          for (const actor of recorded.actors ?? []) {
            assert.deepEqual(
              boundary.native.actors[actor.slot],
              applyActorDelta(beforeBoundary.native.actors[actor.slot], actor),
            );
          }
          if (recorded.buff_diff)
            assert.deepEqual(
              boundary.native.buffs,
              applyBuffDiff(beforeBoundary.native.buffs, recorded.buff_diff),
            );
        } else {
          assert.equal(recorded.boundary.kind, 'final');
          assert.equal(recorded.actors, undefined);
          assert.equal(recorded.targets, undefined);
          assert.equal(recorded.buffs, undefined);
          assert.deepEqual(boundary.native.actors, report.final_actor_states);
          assert.deepEqual(boundary.native.targets, report.final_target_states);
          assert.deepEqual(boundary.native.buffs, report.final_buff_state.instances);
        }
        for (const target of recorded.targets ?? [])
          assert.deepEqual(boundary.native.targets[target.target_index], target);
      }
      for (const target of end.targets) {
        const input = request.targets.find((t) => t.target_index === target.index);
        const hpLoss = report.hit_receipts
          .filter((h) => h.target_index === target.index)
          .reduce((n, h) => n + h.applied_hp_loss, 0);
        assert.equal(target.hp, input.hp_current - hpLoss);
      }
      assert.equal(
        replay.segments.reduce((n, s) => n + s.end - s.start, 0),
        report.absolute_elapsed_us,
      );
      for (const time of [0, 500000, 1000000, 2500000, 4000000, 5000000, 6500000, 20000000]) {
        const state = replay.stateAt(time),
          t = Math.min(time, report.absolute_elapsed_us);
        const receipts = report.hit_receipts.filter((h) => h.time_us <= t);
        assert.equal(state.hits, receipts.length);
        assert.equal(
          state.damage,
          Number(receipts.reduce((sum, hit) => sum + BigInt(hit.rounded_damage), 0n)),
        );
        const frame = report.state_timeline.findLast((entry) => entry.time_us <= t);
        assert.equal(state.active, frame.active_actor_index);
        replay.stateAt(report.absolute_elapsed_us);
        assert.deepEqual(replay.stateAt(time), state);
      }
      for (let i = 0; i < replay.events.length; i++) {
        const state = replay.stateAt(replay.events[i].time, i + 1);
        assert.equal(state.count, i + 1);
        assert.equal(state.last.index, i);
      }
      const start = replay.stateAt(-1, 0);
      assert.equal(start.count, 0);
      const initial = structuredClone(start.native);
      const middle = replay.stateAt(replay.horizon / 2);
      assert.equal(replay.stateAt(replay.horizon).damage, report.total_damage_dealt);
      assert.deepEqual(start.native, initial);
      assert.deepEqual(replay.stateAt(middle.time), middle);
      assert.equal(replay.eventCountAt(-1), 0);
      assert.equal(replay.stateAt(Infinity).time, report.absolute_elapsed_us);
      assert.equal(JSON.stringify(report), before);
      reports++;
    }
  }
for (const preset of SCRIPT_PRESETS) {
  const { compiled, diagnostics } = engine.compileSource(preset.source);
  assert.ok(compiled, `${preset.id}: ${diagnostics.map(({ message }) => message).join(', ')}`);
  const execution = engine.runSourceSample({ compiled, seed: 42 });
  assert.equal(execution.report.execution_completed, true, preset.id);
  assert.equal(execution.report.game_dps_computed, true, preset.id);
  if (preset.id.endsWith('-charge') || preset.id === 'shinku-elyms') {
    assert.ok(execution.report.reaction_counts.Charge > 0, `${preset.id} must trigger Charge`);
  }
  if (['akane-stain', 'akane-sakiri', 'shinku-elyms'].includes(preset.id)) {
    const elymsBurstHits = execution.report.hit_receipts.filter((hit) =>
      execution.report.metadata_catalog[hit.metadata_id].packet.damage_effect_id.startsWith(
        'GE_Player_Elyms_UltraSkill',
      ),
    );
    assert.ok(elymsBurstHits.length > 0, `${preset.id} must reach Elyms's Burst`);
    assert.ok(
      elymsBurstHits.every((hit) =>
        execution.report.metadata_catalog[hit.metadata_id].packet.damage_effect_id.startsWith(
          'GE_Player_Elyms_UltraSkillB',
        ),
      ),
      `${preset.id} must reach Medium Connection before Elyms's Burst on one target`,
    );
  }
  const playback = createReplay(execution.request, execution.report);
  checkInputActions(execution, playback);
  if (preset.id === 'zankou-blackbird') {
    const scorch = playback.events.find(
      (e) =>
        e.hit &&
        execution.report.metadata_catalog[e.hit.metadata_id].packet.damage_effect_id ===
          'ntesim.reaction.scorch',
    );
    assert.ok(scorch);
    assert.ok(logSearchText(scorch, execution.report).includes('zankou · scorch (dot)'));
  }
  if (preset.id === 'shinku-elyms') {
    checkCombatStats(playback);
    const grant = playback.events.find((e) => e.kind === 'shinku_fading_reason_grant');
    assert.equal(logCategory(grant), 'resources');
    assert.match(grant.detail, /Fading Reason \+[\d.]+$/);
    assert.doesNotMatch(grant.detail, /\d+\/\d+/);
  }
  if (preset.id === 'akane-stain') {
    const enhancement = playback.events.find((e) => e.kind === 'elyms_charge_enhancement');
    assert.equal(logCategory(enhancement), 'effects');
    const charge = playback.events.find((e) => e.fanout && e.trace.hit_index !== undefined);
    assert.equal(logCategory(charge), 'resources');
    checkPartialCharge(playback, execution);
    const frame = execution.report.state_timeline.find((f) =>
      f.buff_diff?.upsert?.some(
        (ref) =>
          ref.stacks === 4 &&
          execution.report.buff_catalog[ref.buff_def_id].id.includes('charge_enhancement'),
      ),
    );
    assert.ok(frame);
    const stacked = effects(playback, playback.stateAt(frame.time_us), 0, false).active.find((e) =>
      e.label.includes('Charge Enhancement ×4'),
    );
    assert.equal(stacked?.bonuses, 'Cosmos DMG Bonus 15%');
  }
  if (preset.id === 'chiz-charge') {
    checkFixedCritHits(playback, execution);
    const grain = (kind) => {
      const event = playback.events.find((e) => e.kind === kind);
      assert.ok(event, kind);
      assert.equal(logCategory(event), 'resources', kind);
      return event.detail;
    };
    assert.match(grain('chiz_market_entry'), /28 random draws/);
    assert.match(grain('chiz_market_price'), /Price 1 · Return \+19%/);
    const drop = playback.events.find(
      (e) => e.kind === 'chiz_market_price' && e.trace.data.price_pct < 0,
    );
    assert.ok(drop);
    assert.ok(drop.detail.includes(`Return ${drop.trace.data.price_pct}%`));
    assert.match(
      grain('chiz_market_settlement'),
      /Captured return \+19% · Coin1 base 33000 · Guaranteed CRIT on hit/,
    );
    assert.match(grain('chiz_press_settlement'), /Coin1 base 33000/);
    assert.match(
      grain('chiz_surplus_interest'),
      /Balance 16500 Grain · Gross interest 1650 · Overflow 1650/,
    );
    assert.match(grain('chiz_held_loop_spend'), /Spent 2062\.5 Grain · Coin2 base 6186/);
    const hit = playback.events.find((e) => e.hit?.break_contribution).hit;
    const factors = damageFactors(hit, execution.report, null);
    assert.ok(factors.some((f) => f.label === 'Base Break'));
    assert.deepEqual(factors.slice(-2), [
      { label: 'DEF', value: 'Unavailable' },
      { label: 'RES', value: 'Unavailable' },
    ]);
    const transitions = playback.events.filter(
      (e) => e.kind === 'target_broken' || e.kind === 'target_break_recovered',
    );
    const slots = playback.request.actors.map(({ slot }) => slot);
    const { rows } = eventLogRows(transitions, [...slots, null]);
    assert.deepEqual(
      rows.flatMap((row) => row.cells.at(-1)),
      transitions,
    );
    assert.ok(transitions.some((e) => e.kind === 'target_break_recovered'));
    assert.ok(transitions.some((e) => e.kind === 'target_broken'));
    assert.equal(currentLogEvent([], playback.events.length), undefined);
    assert.equal(currentLogEvent(transitions, transitions[0].index), undefined);
    assert.equal(currentLogEvent(transitions, transitions[1].index), transitions[0]);
    assert.equal(currentLogEvent(transitions, transitions[1].index + 1), transitions[1]);
    for (const e of transitions) {
      assert.equal(logCategory(e), 'impact');
      assert.equal(logSlot(e), null);
      const { title, subtitle } = logCaption(e, true);
      assert.equal(title, e.action);
      assert.match(subtitle, /Target 1/);
      if (e.kind === 'target_broken') {
        assert.equal(e.owner, e.trace.from_actor);
        assert.ok(subtitle.includes('Broken by ' + e.actor));
      }
    }
    const reduction = playback.events.find((e) => e.kind === 'target_break_gauge_reduced');
    assert.equal(logSlot(reduction), reduction.owner);
    assert.equal(logCaption(reduction, false).subtitle, '');
  }
  if (preset.id === 'zankou-blackbird') checkSharedSwitch(execution, playback);
  const hits = playback.events.filter((e) => e.hit);
  checkCastGroups(preset.id, execution.report, playback.events, hits);
  if (hits.length) {
    const best = hits.reduce((a, b) =>
      BigInt(a.hit.rounded_damage) >= BigInt(b.hit.rounded_damage) ? a : b,
    );
    const target = inspectDamage(playback.events, playback.horizon, {
      start: 0,
      end: playback.horizon,
      last: true,
    });
    assert.equal(playback.stateAt(target.time, target.limit).last.index, best.index);
    assert.equal(
      inspectDamage(playback.events, playback.horizon, {
        start: playback.horizon + 1,
        end: playback.horizon + 2,
        last: true,
      }).time,
      playback.horizon,
    );
  }
  assert.equal(playback.stateAt(playback.horizon).hits, execution.report.hits_settled, preset.id);
  checkStudioReplayValidation(preset.id, execution);
  reports++;
}

// Zankou breaks both gauges with one input. Each target gets Daffodill's repeat.
{
  const source = getPresetSource('zankou-break')
    .replace('duration=120', 'duration=20')
    .replace(/^target .+$/m, '$&\n$&');
  const { compiled } = engine.compileSource(source);
  const { request, report } = engine.runSourceSample({ compiled, seed: 42 });
  const { events } = createReplay(request, report);
  const breaks = events.filter((e) => e.hit?.actor_index === 1 && e.hit.break_contribution);
  for (const target of [0, 1]) {
    const pair = breaks.filter((e) => e.hit.target_index === target);
    assert.equal(pair.length, 2);
    assert.deepEqual(castHits(events, report, pair[1]), pair);
  }
}

const { request } = compileNte(getPresetSource('s2'));
const report = wasm.simulateGame(request);
const offField = structuredClone(report);
offField.trace.forEach((e) => {
  if (
    e.event_kind === 'hit_damage' ||
    (e.energy_change && e.energy_change.source !== 'ability_cost') ||
    e.energy_fanout
  )
    e.active_actor = 1;
});
const replay = createReplay(request, offField);
const mintHits = report.hit_receipts.filter((h) => h.actor_index === 0).length;
assert.equal(replay.stateAt(replay.horizon).actors.find((a) => a.slot === 0).hits, mintHits);
assert.equal(replay.events.filter((e) => e.hit && e.owner === 0).length, mintHits);
assert.match(replay.events.find((e) => e.admitted && e.owner === 0).action, /Containment/);
const fanoutIdx = report.trace.findIndex((e) => e.energy_fanout);
assert.ok(fanoutIdx >= 0);
assert.ok(replay.events.some((e) => e.fanout));
const bothChangeAndFanout = structuredClone(report);
bothChangeAndFanout.trace[fanoutIdx].energy_change = {
  source: bothChangeAndFanout.trace[fanoutIdx].energy_fanout.source,
  source_actor_index: 0,
  recipient_actor_index: 0,
  energy_before: 0,
  gross: 0,
  retained: 0,
  overflow: 0,
  energy_after: 0,
};
assert.throws(
  () => createReplay(request, bothChangeAndFanout),
  /both energy_change and energy_fanout/,
);
const emptyFanout = structuredClone(report);
emptyFanout.trace[fanoutIdx].energy_fanout.recipients = [];
assert.throws(() => createReplay(request, emptyFanout), /Invalid typed energy fanout/);
const dupFanout = structuredClone(report);
dupFanout.trace[fanoutIdx].energy_fanout.recipients.push({
  ...dupFanout.trace[fanoutIdx].energy_fanout.recipients[0],
});
assert.throws(() => createReplay(request, dupFanout), /Duplicate recipient in typed energy fanout/);
const badFanoutAfter = structuredClone(report);
badFanoutAfter.trace[fanoutIdx].energy_fanout.recipients[0].energy_after++;
assert.throws(() => createReplay(request, badFanoutAfter), /does not reconcile with its pool/);
const badFanoutBasis = structuredClone(report);
badFanoutBasis.trace[fanoutIdx].energy_fanout.base = '-1/1';
assert.throws(() => createReplay(request, badFanoutBasis), /Invalid packet energy basis/);
const missing = structuredClone(report);
const keptTracePrefix = [0];
for (const entry of missing.trace)
  keptTracePrefix.push(keptTracePrefix.at(-1) + (entry.event_kind !== 'hit_damage' ? 1 : 0));
missing.trace = missing.trace.filter((e) => e.event_kind !== 'hit_damage');
for (const frame of missing.state_timeline) frame.trace_end = keptTracePrefix[frame.trace_end];
assert.equal(
  createReplay(request, missing).stateAt(report.absolute_elapsed_us).hits,
  report.hits_settled,
);
const multiCompiled = engine.compileSource(getPresetSource('s1')).compiled;
const multiRequest = engine.runSourceSample({ compiled: multiCompiled, seed: 42 }).request;
for (const a of multiRequest.actors) {
  a.gear_procs = a.gear_procs.filter((p) => p.kind !== 'fireflies_crit_damage');
}
multiRequest.targets.push({ ...multiRequest.targets[0], target_index: 1 });
const multi = wasm.simulateGame(multiRequest);
assert.equal(multi.execution_completed, true);
assert.equal(
  createReplay(multiRequest, multi).events.filter((e) => e.hit).length,
  multi.hit_receipts.length,
);
assert.throws(() => createReplay(request, { ...report, hits_settled: 99 }), /hit count/);
const liveSource =
  '# 🦀\r\noptions stop=victory iteration=2 crit=random;\r\nmint char lvl=80/80 awakening=0 talent=1;\r\ntarget hp=100000000 def=0 resist%=0; active mint;\r\nrepeat 2 { mint attack; wait(1); }';
const liveCompiled = engine.compileSource(liveSource).compiled;
const liveExecution = engine.runSourceSample({ compiled: liveCompiled, seed: 43 });
const liveReplay = createReplay(liveExecution.request, liveExecution.report);
const inspected = engine.invoke('inspect_source_damage', { compiled: liveCompiled, seed: 43 }).data;
const calculations = verifyDamageInspection(liveExecution.report, inspected);
assert.equal(calculations.size, liveExecution.report.hit_receipts.length);
const mintHit = liveExecution.report.hit_receipts[0];
const mintCalc = calculations.get(mintHit);
const factors = damageFactors(mintHit, liveExecution.report, mintCalc);
assert.deepEqual(
  factors.map((f) => f.label),
  ['ATK', 'Multiplier', 'DMG Bonus', 'CRIT', 'DEF', 'RES'],
);
assert.equal(factors.at(-1).value, '×1.00');
assert.deepEqual(factors.at(-2).parts[0], ['Target DEF', '0']);
assert.deepEqual(damageFactors(mintHit, liveExecution.report, null), []);
assert.throws(
  () => verifyDamageInspection(liveExecution.report, { ...inspected, seed: 42 }),
  /loaded sample/,
);
const wrongHit = structuredClone(inspected);
wrongHit.hits[0].target_index++;
assert.throws(() => verifyDamageInspection(liveExecution.report, wrongHit), /selected hit/);

// Two targets share a timestamp. Preserve the native prefix, even when the log hides a hit.
const multiReplay = createReplay(multiRequest, multi);
const firstHit = multiReplay.events.find((e) => e.hit?.command_index !== undefined);
const group = castHits(multiReplay.events, multi, firstHit);
const simultaneous = group.find(
  (e) => e.time === firstHit.time && e.hit.target_index !== firstHit.hit.target_index,
);
assert.ok(simultaneous);
assert.equal(multiReplay.cursorAt(simultaneous.time, simultaneous.index + 1).last, simultaneous);
const visibleHits = group.filter((e) => e !== firstHit);
assert.equal(currentLogEvent(visibleHits, simultaneous.index + 1), simultaneous);
assert.equal(
  castDamage(group),
  group.reduce((n, e) => n + BigInt(e.hit.rounded_damage), 0n),
);
const another = {
  ...firstHit,
  hit: { ...firstHit.hit, command_index: firstHit.hit.command_index + 1 },
};
const unrelated = { ...firstHit, hit: { ...firstHit.hit, command_index: undefined } };
assert.deepEqual(castHits([...group, another, unrelated], multi, firstHit), group);
assert.deepEqual(castHits([unrelated, { ...unrelated }], multi, unrelated), [unrelated]);
assert.equal(
  castDamage([{ hit: { rounded_damage: '9007199254740993' } }, { hit: { rounded_damage: 2 } }]),
  9007199254740995n,
);
for (const event of liveReplay.events.filter(
  (e) => e.admitted || e.hit?.command_index !== undefined,
)) {
  const loc = eventLocation(liveExecution, event);
  assert.ok(loc);
  assert.match(liveSource.slice(loc.offset, loc.offset + loc.length), /attack/);
}
assert.equal(eventLocation(liveExecution, null), null);

checkJumpControl(engine);
checkNanallyRemoval(engine);

const jiuyuanSource = `
  options duration=12 crit=fixed;
  zero char lvl=80/80 awakening=0 talent=1 start_cycle=100;
  mint char lvl=80/80 awakening=0 talent=1;
  jiuyuan char lvl=80/80 awakening=[3] talent=1 start_energy=100;
  target hp=100000000 def=0 resist%=0 break_gauge=100 max_break_gauge=100 broken_duration=3;
  # Let Mint's delayed Blossom plant a Seed before Burst pauses the world clock.
  active zero; mint swap; wait_until(5); jiuyuan burst; wait(12);
`;
const jiuyuanCompiled = engine.compileSource(jiuyuanSource).compiled;
assert.ok(jiuyuanCompiled);
const jiuyuanExecution = engine.runSourceSample({ compiled: jiuyuanCompiled, seed: 42 });
const jiuyuanReport = jiuyuanExecution.report;
assert.equal(jiuyuanReport.execution_completed, true, jiuyuanReport.halt_diagnostic);
for (const [effect, tags] of [
  ['GE_Player_Kuhara_SeedReaction_Damage', ['State.Damage']],
  [
    'GE_Player_Kuhara_BudBoom_Damage',
    ['State.Damage', 'State.Damage.Attachment', 'ntesim.damage.attachment'],
  ],
]) {
  const hit = jiuyuanReport.hit_receipts.find(
    (hit) => jiuyuanReport.metadata_catalog[hit.metadata_id].packet.damage_effect_id === effect,
  );
  assert.ok(hit, effect);
  const { packet } = jiuyuanReport.metadata_catalog[hit.metadata_id];
  assert.deepEqual(packet.semantic_tags, tags, effect);
  assert.equal(packet.semantic_provenance?.kind, 'modeled', effect);
}
const followup = jiuyuanReport.hit_receipts.find(
  (hit) =>
    jiuyuanReport.metadata_catalog[hit.metadata_id].packet.damage_effect_id ===
    'GE_Player_Kuhara_SeedReaction_Damage',
);
const cause = jiuyuanReport.autonomous_events[followup.autonomous_event_index];
assert.equal(cause.actor_index, followup.actor_index);
assert.equal(cause.trigger.kind, 'settled_hit');
assert.equal(
  jiuyuanReport.metadata_catalog[jiuyuanReport.hit_receipts[cause.trigger.hit_index].metadata_id]
    .packet.damage_effect_id,
  'ntesim.reaction.blossom',
);
const jiuyuanReplay = createReplay(jiuyuanExecution.request, jiuyuanReport);
assert.equal(jiuyuanReplay.stateAt(jiuyuanReplay.horizon).hits, jiuyuanReport.hits_settled);

const markup = stackedBars(
  [{ name: '<script>', values: [2, 3] }],
  [
    { name: 'Skill', color: '#fff' },
    { name: 'Burst', color: '#000' },
  ],
);
assert.doesNotMatch(markup, /<script>/);
assert.match(markup, /width:40%/);
assert.match(markup, /width:60%/);
checkReplayStateValidation(request, report);
checkReplayClocks(engine, report);
checkReplayPrograms(engine);
console.log(
  `Replay: ${reports} actual WASM reports, exact receipt ownership, simultaneous event stepping, rewind, energy/overflow, target HP, field time and immutable reports passed`,
);
