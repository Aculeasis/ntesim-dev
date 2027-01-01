import assert from 'node:assert/strict';
import { readFileSync, mkdirSync, rmSync } from 'node:fs';
import path from 'node:path';
import { CATALOG, weaponTraits } from '../src/domain/catalog';
import { engine } from './native-compiler.ts';
import { calculateTeam, cachedCalculation } from '../../tools/studio_teams.mts';
import { readStudioPresets, validateTeamCatalog } from '../../tools/studio_presets.mjs';
const catalog = JSON.parse(
  readFileSync(new URL('../src/generated/team-list.json', import.meta.url)),
);
const presets = readStudioPresets();
validateTeamCatalog(catalog, presets);
const missing = structuredClone(catalog);
missing.entries.pop();
assert.throws(() => validateTeamCatalog(missing, presets), /Team list is invalid/);
const edited = structuredClone(presets);
edited.scripts.find((s) => s.selectable).source += '\n# local edit';
validateTeamCatalog(catalog, edited);
const cache = path.resolve('../cache/test-team-cache-' + process.pid);
assert.ok(cache.startsWith(path.resolve('../cache') + path.sep));
mkdirSync(cache, { recursive: true });
try {
  let calls = 0;
  const script = presets.scripts.find((s) => s.selectable);
  const calculate = () => ({
    entry: { ...catalog.entries[0], dps: { status: 'ready', mean: ++calls } },
    raw: null,
  });
  const cached = (identity = catalog, fresh = false) =>
    cachedCalculation(script, identity, cache, fresh, calculate);
  assert.equal(cached().entry.dps.mean, 1);
  assert.equal(cached().entry.dps.mean, 1);
  for (const key of ['engine_source_sha256', 'wasm_sha256', 'generator_sha256']) {
    const before = calls;
    assert.equal(
      cached({ ...catalog, [key]: catalog[key] + '-changed' }).entry.dps.mean,
      before + 1,
    );
  }
  const before = calls;
  cachedCalculation(
    { ...script, source: script.source + '\n# edited' },
    catalog,
    cache,
    false,
    calculate,
  );
  assert.equal(calls, before + 1);
  cached(catalog, true);
  assert.equal(calls, before + 2);
} finally {
  rmSync(cache, { recursive: true, force: true });
}
assert.equal(catalog.clock_contract, 'relative-combat-v1');
assert.equal(catalog.timer_policy, 'paused-world-v1');
assert.equal(catalog.relative_duration_us, 120_000_000);
assert.equal(presets.default, 'nanally-blossom');
const control = presets.scripts.find((script) => script.id === 's5');
assert.equal(control.selectable, false);
assert.ok(
  engine.inspectScript(control.source).party.actors.every((a) => a.purchased_qte_level === 8),
);
const curated = presets.scripts.filter((s) => s.selectable);
assert.ok(catalog.entries.every((entry) => entry.dps.status === 'ready'));
assert.ok(catalog.entries.every((entry) => Number.isInteger(entry.dps.mean)));
const rosters = new Set();
const soloCharacters = [];
const standard = new Set(['baicang', 'daffodil', 'jiuyuan', 'sakiri', 'fadia', 'hathor']);
function checkRolls(rolls, expected) {
  const stats = rolls.split(',');
  assert.equal(stats.length, expected, rolls);
  assert.equal(new Set(stats).size, expected, rolls);
  for (const stat of stats) assert.match(stat, /^(atk|hp%|def|cr|cd|dmg|ci|bi)$/);
}
for (const script of curated) {
  const entry = catalog.entries.find((e) => e.id === script.id);
  const rotation = script.source.replace(/#.*$/gm, '');
  assert.doesNotMatch(rotation, /\.(?:time|duration)\b|\bwait_until\s*\(/, script.id);
  assert.equal(entry.options.trials, 1000);
  assert.equal(entry.options.relative_duration_us, 120_000_000);
  assert.equal(entry.options.seed, 42);
  assert.equal(entry.options.crit, 'random');
  const { options } = engine.compileSource(script.source);
  assert.equal(options.strict, false, script.id);
  assert.equal(entry.options.strict, options.strict, script.id);
  assert.equal(options.swap_delay_specified, true, script.id);
  assert.equal(options.swap_delay_us, 200_000, script.id);
  assert.equal(entry.options.swap_delay_us, options.swap_delay_us, script.id);
  assert.deepEqual(entry.targets, [
    {
      airborne_until_us: 0,
      break_profile: {
        broken_duration_us: 10_000_000,
        capacity: '30/1',
        current_gauge: '30/1',
        discord_fraction: '1/10',
      },
      control_immune: true,
      defense: 1080,
      hp_current: 1_000_000_000,
      hp_max: 1_000_000_000,
      is_boss: true,
      level: 80,
      original_atk: 1000,
      resistance: '1/5',
      target_index: 0,
    },
  ]);
  const { party, diagnostics } = engine.inspectScript(script.source);
  assert.deepEqual(diagnostics, []);
  const solo = script.id.startsWith('solo-');
  assert.equal(party.actors.length, solo ? 1 : 4, script.id);
  assert.deepEqual(
    entry.actors.map((a) => a.character_id),
    party.actors.map((a) => a.character_id),
  );
  assert.deepEqual(
    entry.actors.map((a) => a.weapon),
    party.actors.map((a) => a.weapon),
  );
  if (script.id === 'chiz-charge' || script.id === 'solo-chiz') {
    assert.equal(party.actors[0].weapon.id, 'weapon:fork_mamen');
  }
  if (!solo) {
    const roster = party.actors
      .map((a) => a.character_id)
      .sort()
      .join(',');
    assert.ok(!rosters.has(roster));
    rosters.add(roster);
    assert.equal(party.actors.filter((a) => a.set?.id === 'set:Suit11').length, 1);
  }
  const allocations = [
    ...script.source.matchAll(/^# (\w+): (\d+) useful lines; .*\r?\n# C: (.*)\.\r?\n\1 char /gm),
  ];
  assert.equal(allocations.length, party.actors.length, script.id);
  for (const [, name, expected, allocation] of allocations) {
    const [cartridge, ...modules] = allocation.split('; ');
    checkRolls(cartridge, 3);
    let lines = 3;
    let cells = 0;
    for (const group of modules) {
      const match = /^(II|III|IV)(?: x([1-9]\d*))?: (.+)$/.exec(group);
      assert.ok(match, group);
      const [, type, count, rolls] = match;
      const size = { II: 2, III: 3, IV: 4 }[type];
      checkRolls(rolls, 2);
      cells += size * Number(count ?? 1);
      lines += 2 * Number(count ?? 1);
    }
    assert.equal(cells, 20, name);
    assert.equal(lines, Number(expected), name);
  }
  for (const a of party.actors) {
    const character = CATALOG.characters.find((c) => c.id === a.character_id);
    assert.ok(character);
    assert.equal(a.level, 80);
    assert.deepEqual(a.talent_levels, [8, 8, 8]);
    assert.equal(a.purchased_qte_level, 8);
    assert.equal(a.weapon.level, 80);
    const arc = weaponTraits[a.weapon.id.toLowerCase()];
    assert.equal(arc.group, character.group);
    const mamen = a.weapon.id === 'weapon:fork_mamen';
    if (mamen) assert.equal(a.weapon.refinement, 5);
    else if (arc.rarity === 'A') assert.ok([1, 5].includes(a.weapon.refinement));
    else assert.equal(a.weapon.refinement, 1);
    if (solo) {
      const variant = character.slug + (a.gender === 'female' ? '-female' : '');
      assert.equal(script.id, 'solo-' + variant);
      assert.equal(entry.actors[0].gender, a.gender);
      if (character.slug === 'zero') assert.ok(['male', 'female'].includes(a.gender));
      assert.ok([2, 4].includes(a.set.count));
      assert.equal(entry.dps.status, 'ready');
      assert.deepEqual(entry.actors[0].set, a.set);
      soloCharacters.push(variant);
    }
    assert.equal(a.weapon.fons, mamen ? 1_000_000 : undefined);
    const count =
      character.rarity === 'A' || character.slug === 'chiz' || character.slug === 'zero'
        ? 6
        : standard.has(character.slug)
          ? 1
          : 0;
    const special =
      ['zankou-insight', 'zankou-blackbird', 'zankou-lacrimosa', 'akane-sakiri'].includes(
        script.id,
      ) && character.slug === 'sakiri'
        ? [4]
        : ['zankou-insight', 'zankou-blackbird'].includes(script.id) &&
            character.slug === 'daffodil'
          ? [3, 4, 5]
          : script.id === 'zankou-break' && character.slug === 'daffodil'
            ? [3, 5]
            : (script.id === 'zankou-break' && character.slug === 'zankou') ||
                (script.id === 'nitsa-hotori' && character.slug === 'hotori')
              ? [5]
              : null;
    if (special) assert.deepEqual(a.awakening, special);
    else assert.equal(a.awakening.length, count);
  }
}
assert.deepEqual(
  soloCharacters.sort(),
  [...CATALOG.characters.map((c) => c.slug), 'zero-female'].sort(),
);
const names = (id) =>
  catalog.entries
    .find((e) => e.id === id)
    .actors.map((a) => CATALOG.characters.find((c) => c.id === a.character_id).slug)
    .sort();
assert.deepEqual(names('nanally-blossom'), ['hotori', 'jiuyuan', 'nanally', 'zero']);
assert.deepEqual(names('zankou-insight'), ['daffodil', 'iroi', 'sakiri', 'zankou']);
assert.deepEqual(names('shinku-elyms'), ['akane', 'elyms', 'iroi', 'shinku']);
assert.deepEqual(names('exe-nova'), ['blackbird', 'exe', 'linko', 'sakiri']);
assert.deepEqual(names('nitsa-nova'), ['blackbird', 'iroi', 'lacrimosa', 'nitsa']);
assert.deepEqual(names('nitsa-hotori'), ['haniel', 'hotori', 'lacrimosa', 'nitsa']);
assert.deepEqual(names('shinku-standard-charge'), ['hathor', 'jiuyuan', 'shinku', 'zero']);
assert.deepEqual(names('akane-stain'), ['akane', 'blackbird', 'elyms', 'linko']);
assert.deepEqual(names('akane-sakiri'), ['akane', 'blackbird', 'elyms', 'sakiri']);
assert.deepEqual(names('zankou-lacrimosa'), ['blackbird', 'lacrimosa', 'sakiri', 'zankou']);
assert.deepEqual(names('hathor-charge'), ['edgar', 'haniel', 'hathor', 'mint']);
assert.deepEqual(names('aurelia-nova'), ['aurelia', 'daffodil', 'fadia', 'haniel']);
const source =
  'options duration=120 iteration=2 seed=42 crit=random; mint char lvl=80/80 awakening=0 talent=1; target hp=100000000 def=0 resist%=0; active mint; wait(0.1); wait_until(120);';
const zero = calculateTeam(engine, { id: 'zero', label: 'Zero activity', source });
assert.deepEqual(zero.entry.dps, { status: 'ready', mean: 0 });
assert.ok(!Object.hasOwn(zero.entry, 'assumptions'));
assert.deepEqual(
  calculateTeam(engine, { id: 'zero', label: 'Zero activity', source }),
  zero,
  'Cache-free generation is deterministic',
);
const attack = calculateTeam(engine, {
  id: 'attack',
  label: 'Single attack',
  source: source.replace('wait(0.1);', 'mint attack;'),
});
const rawMean = attack.raw.metrics.dps.relative.mean;
assert.notEqual(Math.trunc(rawMean), Math.round(rawMean));
assert.deepEqual(attack.entry.dps, { status: 'ready', mean: Math.round(rawMean) });
const failed = calculateTeam(engine, {
  id: 'failed',
  label: 'Failed',
  source: source.replace('wait(0.1);', 'mint skill, skill;'),
});
assert.equal(failed.entry.dps.status, 'unavailable');
assert.ok(failed.entry.dps.reason.length > 0);
console.log(
  'Team catalog: identity, cache invalidation, zero, rounded DPS, failure and deterministic projection passed',
);
