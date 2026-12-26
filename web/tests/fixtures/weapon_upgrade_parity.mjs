import { nativeJson } from '../fixtures/native.ts';
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync } from 'node:fs';
import { assertNativeParity } from '../native-suite.mjs';
import { buildSearchItems } from '../../src/features/editor/snippets.ts';
import { createReplay } from '../../src/domain/replay/model.ts';

export async function verifyWeaponUpgradeParity({ engine, simulate, input }) {
  const catalog = nativeJson(['studio-build-catalog']);
  const nativeCases = [];
  const {
    characters,
    weapons: weaponNames,
    weaponTraits,
  } = JSON.parse(
    readFileSync(new URL('../../src/generated/catalog.json', import.meta.url), 'utf8'),
  );
  assert.deepEqual(Object.keys(catalog.weapons).sort(), Object.keys(weaponNames).sort());
  assert.deepEqual(Object.keys(weaponTraits).sort(), Object.keys(weaponNames).sort());
  assert.deepEqual(characters.map(({ id }) => id).sort(), Object.keys(catalog.characters).sort());
  for (const { id, group } of characters) {
    assert.equal(catalog.characters[id].group, `ECharacterGroupType::${group}`, id);
  }
  const aliases = new Map(buildSearchItems('weapons').map((item) => [item.id, item.description]));
  const progressionCases = ['1/20', '30/30', '40/40', '50/50', '60/60', '70/70', '80/80'];
  const ranks = {
    'EItemQuality::ITEM_QUALITY_ORANGE': 'S',
    'EItemQuality::ITEM_QUALITY_PURPLE': 'A',
    'EItemQuality::ITEM_QUALITY_BLUE': 'B',
  };
  const checkedGroups = new Set();
  let index = 0;
  for (const [weaponId, weapon] of Object.entries(catalog.weapons)) {
    const traits = weaponTraits[weaponId];
    assert.equal(weapon.group, `ECharacterGroupType::${traits.group}`, weaponId);
    assert.equal(
      traits.rarity,
      ranks[catalog.weapon_definitions[weapon.weapon_id.split(':')[1]].ItemQuality],
      weaponId,
    );
    const progression = progressionCases[index++ % progressionCases.length];
    const character = characters.find(({ id }) => catalog.characters[id].group === weapon.group);
    assert.ok(character, weaponId);
    const fons = weaponId === 'weapon:fork_mamen' ? ' fons=0' : '';
    const source = `options iteration=1 duration=4 crit=fixed;
      ${character.slug} char lvl=80/80 awakening=0 talent=1;
      ${character.slug} add weapon=${aliases.get(weaponId)} lvl=${progression} refine=1${fons};
      target hp=100000000 def=0 resist%=0 boss=false;
      active ${character.slug}; ${character.slug} attack;`;
    if (!checkedGroups.has(weapon.group)) {
      const expected = Object.fromEntries(
        Object.entries(catalog.weapons)
          .filter(([, candidate]) => candidate.group === weapon.group)
          .map(([id, candidate]) => [
            id,
            ranks[catalog.weapon_definitions[candidate.weapon_id.split(':')[1]].ItemQuality],
          ]),
      );
      assert.deepEqual(engine.weaponChoices(source, 0), { ranks: expected });
      checkedGroups.add(weapon.group);
    }
    const compiled = engine.compileScript(source);
    const sourcePath = `${input}.nte`;
    writeFileSync(sourcePath, source);
    const response = engine.invoke('compile_source', { source }).data;
    assert.deepEqual(response, nativeJson(['compile-script', sourcePath]));
    assert.equal(response.party.actors[0].weapon.id, weaponId);
    const { request } = compiled;
    const report = await simulate(request);
    assert.ok(report.execution_completed && report.invariants_passed, weaponId);
    assert.equal(report.success, true, weaponId);
    nativeCases.push({ request, report });
    assert.deepEqual(report, engine.simulateGame(request));
    assert.equal(
      createReplay(request, report).stateAt(report.absolute_elapsed_us).hits,
      report.hits_settled,
    );
  }
  assertNativeParity(nativeCases);
}
