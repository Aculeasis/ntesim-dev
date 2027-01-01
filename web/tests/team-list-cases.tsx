import assert from 'node:assert/strict';
import { renderToStaticMarkup } from 'react-dom/server';
import {
  TEAM_CATALOG,
  partyEntries,
  soloRanking,
  filterTeams,
  emptyTeamFilters,
  teamCharacterCounts,
} from '../src/domain/team-list';
import { CATALOG } from '../src/domain/catalog';
import { TeamListRow } from '../src/features/team/TeamListRow';
import { TeamListDialog } from '../src/features/team/TeamListDialog';
import { RosterPicker } from '../src/features/team/RosterPicker';
import { SCRIPT_PRESETS } from '../src/domain/presets';
import { nameTag } from '../src/domain/script-name';

const entries = partyEntries;
assert.deepEqual(
  TEAM_CATALOG.entries.map((e) => e.id),
  SCRIPT_PRESETS.map((s) => s.id),
);
for (const preset of SCRIPT_PRESETS) {
  assert.equal(nameTag(preset.source)?.name, preset.label, preset.id);
}
const id = (name: string) => CATALOG.characters.find((c) => c.name === name)!.id;
const ids = (include: string[], exclude: string[] = [], query = '') =>
  filterTeams(entries, { include: include.map(id), exclude: exclude.map(id), query }).map(
    (e) => e.id,
  );
assert.deepEqual(ids([], [], 'mint HOT'), ['mint-blossom']);
assert.deepEqual(ids([], [], 'mint SAK'), []);
assert.deepEqual(ids(['Nanally', 'Hotori'], ['Iroi']), ['nanally-blossom']);
assert.deepEqual(ids(['Mint', 'Sakiri'], ['Zero']), []);
assert.deepEqual(ids(['Mint'], ['Mint']), []);
assert.deepEqual(ids([], [], 'NoSuchCharacter'), []);
assert.ok(ids([], ['Mint']).includes('zankou-insight'));
assert.equal(filterTeams(entries, emptyTeamFilters).length, entries.length);
assert.ok(
  !entries.some((entry) => ['s1', 's2', 's3', 's4', 's5', 'baicang-domain'].includes(entry.id)),
);
const base = entries[0];
const unavailable = {
  ...base,
  id: 'unavailable',
  dps: { status: 'unavailable' as const, reason: '<bad>' },
};
const ranked = filterTeams(
  [
    unavailable,
    { ...base, id: 'z', dps: { status: 'ready', mean: 0 } },
    { ...base, id: 'b', dps: { status: 'ready', mean: 100.02 } },
    { ...base, id: 'a', dps: { status: 'ready', mean: 100.02 } },
    { ...base, id: 'c', dps: { status: 'ready', mean: 100.01 } },
  ],
  emptyTeamFilters,
);
assert.deepEqual(
  ranked.map((e) => e.id),
  ['a', 'b', 'c', 'z', 'unavailable'],
);
const mint = entries.find((e) => e.id === 'mint-blossom')!;
const partial = { ...mint, actors: [mint.actors[0]] };
const noop = () => {};
const dialog = renderToStaticMarkup(
  <TeamListDialog
    filters={emptyTeamFilters}
    onFilters={noop}
    onSelect={noop}
    onClose={noop}
    busy={false}
  />,
);
assert.match(dialog, /<dialog[^>]*aria-label="Team list"/);
assert.doesNotMatch(dialog, /aria-labelledby=|<h2|>Team list</);
assert.match(dialog, /aria-label="Search characters"/);
assert.match(dialog, /aria-label="Solo DPS"/);
assert.doesNotMatch(dialog, /data-team-id="solo-/);
const solo = soloRanking[1];
const soloRow = renderToStaticMarkup(
  <TeamListRow entry={solo} soloRank={2} busy={false} onSelect={noop} onCopy={noop} />,
);
assert.equal((soloRow.match(/class="compact-character/g) ?? []).length, 1);
assert.doesNotMatch(soloRow, /empty-slot/);
assert.match(soloRow, />#2<\/button>/);
assert.match(soloRow, /Copy solo link/);
for (const [query, expected] of [
  ['zero male', 'solo-zero'],
  ['zero female', 'solo-zero-female'],
]) {
  const found = filterTeams(soloRanking, { ...emptyTeamFilters, query });
  assert.deepEqual(
    found.map((e) => e.id),
    [expected],
  );
}
const row = renderToStaticMarkup(
  <TeamListRow entry={partial} busy={false} onSelect={noop} onCopy={noop} />,
);
assert.equal((row.match(/class="compact-character/g) ?? []).length, 4);
assert.equal((row.match(/empty-slot/g) ?? []).length, 3);
assert.match(row, /Mint/);
assert.match(row, /Fluff of Fleetness/);
assert.match(row, /Fireflies and the Forest/);
assert.match(row, /T1/);
assert.doesNotMatch(row, /weapon-card|card-toggle|card-details/);
assert.doesNotMatch(row, /<details|<summary|Calculation details/);
assert.match(row, /compact-equipment" tabindex="0"/);
assert.doesNotMatch(row, /class="compact-equipment"[^>]*title=/);
assert.match(row, /<button[^>]*class="team-row-copy"[^>]*aria-label="Copy team link for /);
const busyRow = renderToStaticMarkup(
  <TeamListRow entry={mint} busy onSelect={noop} onCopy={noop} />,
);
assert.match(busyRow, /disabled=""/);
assert.match(busyRow, /A6/);
assert.doesNotMatch(busyRow, /empty-slot/);
const missing = renderToStaticMarkup(
  <TeamListRow entry={unavailable} busy={false} onSelect={noop} onCopy={noop} />,
);
assert.match(missing, /Unavailable/);
assert.match(missing, /&lt;bad&gt;/);
const counts = teamCharacterCounts(entries);
const picker = renderToStaticMarkup(
  <RosterPicker mode="include" selected={[id('Mint')]} counts={counts} onChange={() => {}} />,
);
assert.match(picker, /Clear All/);
assert.equal((picker.match(/aria-pressed="true"/g) ?? []).length, 1);
const mintCount = counts.get(id('Mint')) ?? 0;
assert.ok(mintCount > 0);
assert.match(
  picker,
  new RegExp(
    `aria-label="Mint"[^>]*>(?:(?!<\\/button>).)*?<span class="roster-count" aria-hidden="true">${mintCount}</span>`,
  ),
);
assert.equal((picker.match(/class="roster-count"/g) ?? []).length, counts.size);
const filteredCounts = teamCharacterCounts(
  filterTeams(entries, { query: '', include: [id('Mint')], exclude: [] }),
);
const filteredPicker = renderToStaticMarkup(
  <RosterPicker
    mode="include"
    selected={[id('Mint')]}
    counts={filteredCounts}
    onChange={() => {}}
  />,
);
assert.equal((filteredPicker.match(/class="roster-count"/g) ?? []).length, filteredCounts.size);
assert.ok(filteredCounts.size < counts.size);
for (const character of CATALOG.characters.filter((c) => !filteredCounts.has(c.id))) {
  assert.doesNotMatch(
    filteredPicker,
    new RegExp(`aria-label="${character.name}"[^>]*>(?:(?!<\\/button>).)*?roster-count`),
  );
}
