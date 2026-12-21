import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { gameParityFixture } from './game-parity.mjs';
import { compileNte } from './native-compiler.ts';
import { validateObservations } from '../src/domain/reports/validation.ts';

const output = new URL('../../cache/verification/zero-first-hit/', import.meta.url);
const { native, bytes, wasm, assertWorker } = gameParityFixture(output);
const source = `options duration=2 iteration=1 crit=fixed;
zero char lvl=80/80 awakening=1 talent=1,1,1 qte=1;
mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
target hp=10000000 def=1080 resist%=0 lvl=80; active zero;
zero skill;
`;
const publicRequest = compileNte(source).request;
const femaleSource = source.replace('zero char', 'zero char gender=female');
const female = compileNte(femaleSource).request;
assert.equal(female.actors[0].gender, 'female');
assert.equal(wasm.inspectScript(femaleSource).party.actors[0].gender, 'female');
const femaleReport = wasm.simulateGame(female);
assert.deepEqual(femaleReport, native(female, 'female'));
await assertWorker(female, femaleReport);
const publicReport = wasm.simulateGame(publicRequest);
assert.deepEqual(publicReport, native(publicRequest, 'public-script'));
validateObservations(publicRequest, publicReport);
const request = structuredClone(publicRequest);
request.actors[0].talent_levels = [1, 1, 1];
request.actors[0].static_stats.atk = '1000/1';
request.actions[0] = {
  ...request.actions[0],
  atk_rate: '1/1',
  energy_cost: 0,
  recovery_us: 0,
  cooldown_us: 0,
  hit_delay_us: 100,
};
const cases = [];
const skillPackets = [
  'GE_Player_Female046_Skill1_Damage',
  'GE_Player_Female046_Skill2_Damage',
  'GE_Player_Female046_Skill3_Damage',
  'GE_Player_Female046_Skill4_Damage',
];
function assertSkillPackets(report, hits, extraHits) {
  const effects = hits.map(
    (hit) => report.metadata_catalog[hit.metadata_id].packet.damage_effect_id,
  );
  assert.deepEqual(effects.slice(0, 4), skillPackets);
  assert.equal(
    effects.filter((effect) => effect.startsWith('GE_Player_Female046_Skill_Kill_Damage')).length,
    extraHits,
  );
}
for (const level of [79, 80, 81]) {
  const input = structuredClone(request);
  input.targets[0].level = level;
  const report = wasm.simulateGame(input);
  validateObservations(input, report);
  assert.deepEqual(report, native(input, `level-${level}`));
  assert.equal(report.hits_settled, level <= 80 ? 5 : 4);
  assertSkillPackets(report, report.hit_receipts, level <= 80 ? 1 : 0);
  // Four base packets (0.2 + 0.2 + 1.256 + 1.344) at 1000 ATK and half defense.
  // A1 adds 200% at 80% effective damage for targets up to the actor's level.
  assert.equal(report.total_damage_exact, level <= 80 ? '3100/1' : '1500/1');
  cases.push({ level, hits: report.hits_settled, total: report.total_damage_exact });
}
const overlapping = structuredClone(request);
overlapping.actions.push({ ...overlapping.actions[0], timestamp_us: 10, hit_delay_us: 10 });
overlapping.actions.push({
  kind: 'switch_actor',
  timestamp_us: 15,
  target_actor_index: 1,
  cooldown_us: 0,
});
const report = wasm.simulateGame(overlapping);
validateObservations(overlapping, report);
assert.deepEqual(report, native(overlapping, 'overlapping-off-field'));
const zeroHits = report.hit_receipts.filter((hit) => hit.actor_index === 0);
const supportHits = report.hit_receipts.filter((hit) => hit.actor_index === 1);
assert.deepEqual(
  zeroHits.map((hit) => hit.command_index),
  [1, 1, 1, 1, 1, 0, 0, 0, 0, 0],
);
assert.equal(supportHits.length, 1);
assert.equal(supportHits[0].command_index, 2);
assert.equal(
  report.metadata_catalog[supportHits[0].metadata_id].packet.damage_effect_id,
  'GE_Player_Mint_QTE1_Damage',
);
assert.equal(supportHits[0].switch_origin.kind, 'support');
assert.equal(report.hits_settled, zeroHits.length + supportHits.length);
for (const commandIndex of [0, 1]) {
  const hits = zeroHits.filter((hit) => hit.command_index === commandIndex);
  assertSkillPackets(report, hits, 1);
}
assert.deepEqual(report, wasm.simulateGame(overlapping));
const wrongCommand = structuredClone(report);
wrongCommand.hit_receipts[0].command_index = 2;
assert.throws(() => validateObservations(overlapping, wrongCommand), /command identity/);
await assertWorker(overlapping, report);
writeFileSync(
  new URL('verification.json', output),
  JSON.stringify(
    {
      status: 'passed',
      quality: 'incomplete',
      engine_source_sha256: report.engine_source_sha256,
      wasm_sha256: createHash('sha256').update(bytes).digest('hex'),
      cases,
      full_native_wasm_worker_parity: true,
      exact_replay: true,
    },
    null,
    2,
  ) + '\n',
);
console.log(
  'Zero A1: four-packet Skills, levels 79/80/81, off-field overlapping casts, per-target first-hit gating, independent damage arithmetic, and full CLI/WASM/Worker report parity.',
);
