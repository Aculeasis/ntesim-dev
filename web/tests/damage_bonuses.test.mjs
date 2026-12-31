import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { gameParityFixture } from './game-parity.mjs';
import { compileNte } from './native-compiler.ts';
import { fraction } from '../src/domain/reports/statistics.ts';
import { nativeJson } from './fixtures/native.ts';
import { fileURLToPath } from 'node:url';

const output = new URL('../../cache/verification/damage-bonuses/', import.meta.url);
const { native, bytes, wasm, assertWorker } = gameParityFixture(output);
const modifierSource = `# preserved modifier setup
options duration=2 iteration=1 crit=fixed;
mint char lvl=80/80 awakening=0 talent=1;
mint add stats attack_dmg%=0.20 skill_dmg%=0.30 burst_dmg%=0.40 summon_dmg%=0.15
  resist_pen%=0.25 mental_pen%=0 chaos_pen%=0.40;
target hp=10000000 def=0 resist%=0.20; active mint; mint attack;
`;
const modifierPath = new URL('authored-modifiers.nte', output);
writeFileSync(modifierPath, modifierSource);
const modifierCompiled = compileNte(modifierSource);
const nativeCompiled = nativeJson(['compile-script', fileURLToPath(modifierPath)]);
assert.deepEqual(wasm.compileSource(modifierSource), nativeCompiled);
const modifiers = modifierCompiled.request.actors[0].static_stats.combat_modifiers;
assert.equal(modifiers.channel_penetration.MENTAL, '0/1');
assert.equal(modifiers.channel_penetration.CHAOS, '2/5');
assert.equal(modifiers.channel_penetration.NATURE, undefined);
const modifierInspection = wasm.inspectScript(modifierSource);
assert.deepEqual(modifierInspection, nativeJson(['inspect-script', fileURLToPath(modifierPath)]));
const actor = modifierInspection.party.actors[0];
const modifierBuild = {
  slot: actor.slot,
  level: actor.level,
  max_level: actor.max_level,
  awakening: actor.awakening,
  talent_levels: actor.talent_levels,
  purchased_qte_level: actor.purchased_qte_level,
  weapon: actor.weapon,
  set: actor.set,
  additive_stats: { ...actor.additive_stats, hp: '100/1', mental_penetration: '0/1' },
};
const editedModifiers = wasm.editBuild(modifierSource, modifierBuild);
assert.ok(editedModifiers.startsWith('# preserved modifier setup\n'));
writeFileSync(modifierPath, editedModifiers);
const editedInspection = wasm.inspectScript(editedModifiers);
assert.deepEqual(editedInspection, nativeJson(['inspect-script', fileURLToPath(modifierPath)]));
assert.equal(editedInspection.party.actors[0].additive_stats.mental_penetration, '0/1');
const clearedAdditions = { ...actor.additive_stats };
delete clearedAdditions.mental_penetration;
const inheritedModifiers = wasm.editBuild(modifierSource, {
  ...modifierBuild,
  additive_stats: clearedAdditions,
});
assert.equal(
  compileNte(inheritedModifiers).request.actors[0].static_stats.combat_modifiers.channel_penetration
    .MENTAL,
  undefined,
);
const modifierReport = wasm.simulateGame(modifierCompiled.request);
assert.equal(modifierReport.hit_receipts[0].non_crit_damage, '340912/4375');
assert.deepEqual(modifierReport, native(modifierCompiled.request, 'authored-modifiers'));
await assertWorker(modifierCompiled.request, modifierReport);
const partyRow = 'party add stats cr%=0.02*2 hp=150; # real estate';
const partySource = `options duration=2 iteration=1 crit=fixed puka=1;
${partyRow}
mint char lvl=80/80 awakening=0 talent=1;
mint add stats cr%=0.30 hp=50;
sakiri char lvl=80/80 awakening=0 talent=1;
party add stats atk%=0.1;
target hp=10000000 def=0 resist%=0; active mint; mint attack;`;
const partyPath = new URL('party-stats.nte', output);
writeFileSync(partyPath, partySource);
assert.deepEqual(
  wasm.compileSource(partySource),
  nativeJson(['compile-script', fileURLToPath(partyPath)]),
);
const partyInspection = wasm.inspectScript(partySource);
assert.deepEqual(partyInspection, nativeJson(['inspect-script', fileURLToPath(partyPath)]));
const partyActor = partyInspection.party.actors[0];
assert.deepEqual(partyActor.additive_stats, { crit_rate: '3/10', hp: '50/1' });
assert.ok(partyActor.build_decomposition.contributions.some(({ source }) => source === 'party'));
const partyBuild = {
  slot: partyActor.slot,
  level: partyActor.level,
  max_level: partyActor.max_level,
  awakening: partyActor.awakening,
  talent_levels: partyActor.talent_levels,
  purchased_qte_level: partyActor.purchased_qte_level,
  weapon: partyActor.weapon,
  set: partyActor.set,
  additive_stats: partyActor.additive_stats,
};
assert.equal(wasm.editBuild(partySource, partyBuild), partySource);
for (const additions of [{ ...partyActor.additive_stats, hp: '100/1' }, {}]) {
  const edited = wasm.editBuild(partySource, { ...partyBuild, additive_stats: additions });
  assert.ok(edited.includes(partyRow));
  assert.ok(edited.includes('party add stats atk%=0.1;'));
  writeFileSync(partyPath, edited);
  const inspected = wasm.inspectScript(edited);
  assert.deepEqual(inspected, nativeJson(['inspect-script', fileURLToPath(partyPath)]));
  assert.deepEqual(inspected.party.actors[0].additive_stats, additions);
  assert.deepEqual(
    inspected.party.actors[1].static_stats,
    partyInspection.party.actors[1].static_stats,
  );
  assert.equal(wasm.editBuild(edited, { ...partyBuild, additive_stats: additions }), edited);
}
const partyRequest = compileNte(partySource).request;
const partyReport = wasm.simulateGame(partyRequest);
assert.deepEqual(partyReport, native(partyRequest, 'party-stats'));
await assertWorker(partyRequest, partyReport);
const source = `options duration=2 iteration=1 crit=fixed;
mint char lvl=80/80 awakening=0 talent=1;
mint add stats dmg%=0.1 chaos%=0.01 cosmos%=0.02 incantation%=0.03 lakshana%=0.04 anima%=0.05 psyche%=0.06;
mint add stats dmg%=0.02 cosmos%=0.01;
sakiri char lvl=80/80 awakening=0 talent=1;
target hp=10000000 def=0 resist%=0; active mint;
mint attack;
`;
const request = compileNte(source).request;
assert.equal(fraction(request.actors[0].static_stats.damage_bonus), 0.12);
assert.equal(fraction(request.actors[0].static_stats.elemental_bonuses.COSMOS), 0.03);
assert.equal(request.actors[0].static_stats.elemental_bonus, '0/1');
const publicReport = wasm.simulateGame(request);
assert.deepEqual(publicReport, native(request, 'public-script'));
// Frozen GE_Player_Mint_Melee1_Damage_New coordinate 0 is 0.104 = 13/125.
// Source ATK 176+296+124=596; general 12% + Anima 5% -> 72.52128.
assert.equal(publicReport.hit_receipts[0].non_crit_damage, '226629/3125');
const mixed = structuredClone(request);
mixed.actors[0].static_stats.atk = '1000/1';
delete mixed.actors[0].talent_levels;
mixed.actions = [];
mixed.action_metadata = {};
const elements = ['CHAOS', 'COSMOS', 'INCANTATION', 'LAKSHANA', 'NATURE', 'PSYCHE'];
for (const [index, element] of elements.entries()) {
  mixed.actions.push({
    kind: 'invoke_ability',
    timestamp_us: index * 10,
    actor_index: 0,
    ability_id: 'bonus-test',
    array_index: 0,
    damage_effect_id: 'bonus-effect',
    atk_rate: '1/1',
    energy_cost: 0,
    hit_delay_us: 100,
    recovery_us: 0,
    cooldown_us: 0,
  });
  mixed.action_metadata[index] = {
    ability_id: 'bonus-test',
    damage_effect_id: 'bonus-effect',
    action_gameplay_tags: ['Ability.Skill'],
    damage_type_ex: `EExecutionDamageTypeEX::DAMAGE_TYPE_${element}`,
    fixed_crit_rate: { kind: 'no_override' },
  };
}
mixed.actions.push({
  kind: 'switch_actor',
  timestamp_us: 60,
  target_actor_index: 1,
  cooldown_us: 0,
});
const report = wasm.simulateGame(mixed);
assert.equal(report.execution_completed, true);
const expected = [1130, 1150, 1150, 1160, 1170, 1180];
assert.deepEqual(
  report.hit_receipts.map((hit) => hit.non_crit_damage),
  expected.map((value) => value + '/1'),
);
assert.deepEqual(report, native(mixed, 'mixed-packets'));
assert.deepEqual(report, wasm.simulateGame(mixed));
await assertWorker(mixed, report);
writeFileSync(
  new URL('verification.json', output),
  JSON.stringify(
    {
      status: 'passed',
      quality: 'incomplete',
      engine_source_sha256: report.engine_source_sha256,
      wasm_sha256: createHash('sha256').update(bytes).digest('hex'),
      public_native_packet_damage: publicReport.hit_receipts[0].non_crit_damage,
      mixed_packet_expected: expected,
      full_native_wasm_worker_parity: true,
      exact_replay: true,
    },
    null,
    2,
  ) + '\n',
);
console.log(
  'General/element bonuses: native Mint arithmetic, all six off-field packet elements, exact CLI/WASM/Worker report parity.',
);
