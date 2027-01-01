import assert from 'node:assert/strict';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { editedTextareaSource, formattedRange } from '../src/components/ui/textareaRange';
import { toggleLineComments } from '../src/features/editor/comments';
import { highlightTokens, MAX_HIGHLIGHT_TOKENS } from '../src/features/editor/highlight';
import { SearchDialog } from '../src/features/editor/SearchDialog';
import { GalleryFilterPanel } from '../src/features/editor/GalleryFilters';
import { CATALOG } from '../src/domain/catalog';
import { buildSearchItems } from '../src/features/editor/snippets';
import { engine } from './native-compiler';

assert.deepEqual(
  highlightTokens('set mint.res.cycle = 100; target resist%=0.2;').filter(
    ({ text }) => text === 'set' || text === 'resist%',
  ),
  [
    { text: 'set', type: 'keyword' },
    { text: 'resist%', type: 'stat' },
  ],
);

{
  const source = String.raw`"a\"b" wait(1ms) # comment`;
  const tokens = highlightTokens(source);
  assert.deepEqual(
    tokens.filter(({ type }) => type).map(({ type }) => type),
    ['string', 'function', 'number', 'comment'],
  );
  assert.equal(tokens.map(({ text }) => text).join(''), source + '\n');

  const draft = String.raw`'editing\' a string`;
  assert.deepEqual(highlightTokens(draft), [{ text: draft, type: 'string' }, { text: '\n' }]);

  const largeDraft = 'draft '.repeat(MAX_HIGHLIGHT_TOKENS + 1);
  assert.deepEqual(highlightTokens(largeDraft), [{ text: largeDraft + '\n' }]);
}

for (const category of ['characters', 'weapons', 'cartridges']) {
  const names = buildSearchItems(category).map(({ name }) => name);
  assert.deepEqual(
    names,
    names.toSorted((a, b) => a.localeCompare(b)),
    category,
  );
}

assert.equal(buildSearchItems('weapons', 'fork_appliance')[0]?.name, 'Real Music');
const [lonePawn] = buildSearchItems('weapons', 'E8=Q#');
const [nitsa] = buildSearchItems('characters', 'Nitsa', {
  element: ['Psyche'],
  group: ['CHARACTER_GROUP_TYPE_ONE'],
});
assert.equal(lonePawn.code, 'fork_nitsa');
assert.deepEqual(
  engine.compileSource(`options duration=4 crit=fixed;
    ${nitsa.code}
    nitsa add weapon=${lonePawn.code} refine=5;
    target hp=100000000 def=0 resist%=0; active nitsa; nitsa attack;`).diagnostics,
  [],
);

for (const category of ['characters', 'weapons'] as const) {
  const dialog = renderToStaticMarkup(createElement(SearchDialog, { category, onClose: () => {} }));
  assert.match(dialog, /class="filter-toggle".*class="dialog-close"/);
  const panel = renderToStaticMarkup(
    createElement(GalleryFilterPanel, { category, filters: {}, onChange: () => {} }),
  );
  const labels = Array.from(panel.matchAll(/role="group" aria-label="([^"]+)"/g), (m) => m[1]);
  assert.deepEqual(
    labels,
    category === 'characters' ? ['Grade', 'Element', 'Role', 'Arc type'] : ['Grade', 'Arc type'],
  );
  assert.equal(panel.includes('data-rank="B"'), category === 'weapons');
  for (const type of ['solid', 'liquid', 'plasma', 'gas', 'condensate']) {
    assert.ok(panel.includes(`assets/artwork/arcs_${type}.webp`));
  }
  assert.doesNotMatch(panel, /disabled/);
}

for (const c of CATALOG.characters) {
  assert.ok(['Damage', 'Buff', 'Survival'].includes(c.role), c.name);
  assert.ok(['S', 'A'].includes(c.rarity), c.name);
}

const liquid = ['CHARACTER_GROUP_TYPE_TWO'];
const mintFilters = { rarity: ['A'], element: ['Anima'], role: ['Damage'], group: liquid };
const mintPanel = renderToStaticMarkup(
  createElement(GalleryFilterPanel, {
    category: 'characters',
    filters: mintFilters,
    onChange: () => {},
  }),
);
const disabledOptions = Array.from(
  mintPanel.matchAll(/<button[^>]*disabled[^>]*>(?:<img[^>]*>)?([^<]+)<\/button>/g),
  (match) => match[1],
);
assert.ok(disabledOptions.includes('Gas'));
assert.ok(disabledOptions.includes('Buff'));
assert.ok(!disabledOptions.includes('Liquid'));
assert.ok(!disabledOptions.includes('Damage'));
assert.deepEqual(
  buildSearchItems('characters', '', mintFilters),
  buildSearchItems('characters', 'mint'),
);
assert.deepEqual(buildSearchItems('characters', 'mint', { role: ['Buff'] }), []);
assert.deepEqual(
  buildSearchItems('characters', 'mint', { group: ['CHARACTER_GROUP_TYPE_ONE'] }),
  [],
);
assert.deepEqual(buildSearchItems('characters', 'mint', { element: ['Cosmos'] }), []);
assert.deepEqual(buildSearchItems('characters', 'mint', { rarity: ['S'] }), []);
const liquidArcs = buildSearchItems('weapons', 'fork_', { group: liquid, rarity: ['A', 'S'] });
assert.ok(liquidArcs.some((item) => item.name === 'The Last Rose'));
assert.ok(liquidArcs.some((item) => item.name === 'Mind Royale'));
assert.ok(!liquidArcs.some((item) => item.name === 'Real Music' || item.name === 'Dotted Horizon'));
assert.deepEqual(buildSearchItems('weapons', 'fork_appliance', { group: liquid, rarity: ['B'] }), [
  buildSearchItems('weapons', 'Real Music')[0],
]);

const [weapon] = buildSearchItems('weapons', 'Mind Royale');
const [cartridge] = buildSearchItems('cartridges', 'crimsontwinbutterflies');
assert.equal(weapon.description, 'fork_lingganzhongjiezhe');
assert.equal(cartridge.description, 'crimsontwinbutterflies');
assert.equal(weapon.code, 'fork_lingganzhongjiezhe');
assert.equal(cartridge.code, 'crimsontwinbutterflies');
assert.equal(buildSearchItems('weapons', 'Contemplative Cat')[0].code, 'fork_mamen');
assert.equal(
  buildSearchItems('stats', 'Contemplative Cat Fons')[0].code,
  'chiz add weapon=fork_mamen refine=1 fons=1000000;',
);
const cartridgeGallery = renderToStaticMarkup(
  createElement(SearchDialog, {
    category: 'cartridges',
    onClose: () => {},
  }),
);
assert.match(cartridgeGallery, /<small>crimsontwinbutterflies<\/small>/);
assert.doesNotMatch(cartridgeGallery, /filter-toggle/);
assert.match(cartridgeGallery, /<img[^>]+alt="Crimson: Twin Butterflies"/);
assert.doesNotMatch(cartridgeGallery, /<small>set:Suit/);
assert.match(cartridgeGallery, /Select an item to copy its script ID\./);
assert.equal(buildSearchItems('stats', 'Fixed crit policy').length, 0);
const [partyStats] = buildSearchItems('stats', 'Party stats');
assert.equal(partyStats.code, 'party add stats cr%=0.04;');
assert.ok(
  highlightTokens(partyStats.code).some(({ text, type }) => text === 'party' && type === 'keyword'),
);
assert.deepEqual(
  engine.compileSource(`options stop=victory;
    ${partyStats.code}
    mint char lvl=80/80 awakening=0 talent=1;
    target hp=10000000 def=0 resist%=0; active mint; mint attack;`).diagnostics,
  [],
);

const actionsGallery = renderToStaticMarkup(
  createElement(SearchDialog, { category: 'actions', onClose: () => {} }),
);
assert.match(actionsGallery, /<strong>for range<\/strong>/);
assert.match(actionsGallery, /Select a snippet to copy it to the clipboard\./);
const [range] = buildSearchItems('actions', 'for range');
assert.match(range.code, /^for i in 0\.\.6 \{/);
assert.ok(
  highlightTokens(range.code).some(({ text, type }) => text === 'in' && type === 'keyword'),
);

const [breakable] = buildSearchItems('targets', 'Breakable dummy');
const [forceBreak] = buildSearchItems('targets', 'Force Break on t0');
const source = `options stop=victory iteration=1;
mint char lvl=80/80 awakening=0 talent=1;
mint add weapon=${weapon.code} refine=5;
mint add cartridge=${cartridge.code} count=4;
${breakable.code}
active mint;
set mint.res.cycle = 100;
${forceBreak.code}
mint attack;`;
const { compiled, diagnostics } = engine.compileSource(source);
assert.deepEqual(diagnostics, []);
assert.ok(compiled);
const { report } = engine.runSourceSample({ compiled, seed: 42 });
assert.equal(report.execution_completed, true);
assert.ok(report.trace.some((event) => event.event_kind === 'target_broken'));

const rails = buildSearchItems('targets', 'Stage 12');
assert.ok(rails.some((item) => item.name.includes('Mammon')));
for (const item of rails) {
  const result = engine.compileSource(source.replace(breakable.code, item.code));
  assert.deepEqual(result.diagnostics, [], item.name);
  assert.ok(result.compiled);
  const [target] = result.compiled.request.targets;
  assert.equal(target.is_boss, true, item.name);
  assert.equal(target.level, 90, item.name);
  assert.equal(target.defense, 1080, item.name);
  const { MENTAL, ...elements } = target.elemental_resistances ?? {};
  assert.equal(Object.keys(elements).length, 2, item.name);
  assert.equal(MENTAL, item.name.includes('Serenetti') ? '1/10' : undefined, item.name);
}

const rangeSource = source.replace('mint attack;', range.code);
const rangeResult = engine.compileSource(rangeSource);
assert.deepEqual(rangeResult.diagnostics, []);
assert.ok(rangeResult.compiled);
const rangeRun = engine.runSourceSample({ compiled: rangeResult.compiled, seed: 42 });
assert.equal(rangeRun.report.execution_completed, true);
assert.equal(
  rangeRun.report.trace.filter((event) => event.event_kind === 'invoke_ability').length,
  6,
);

const applyCommentEdit = (text: string, start: number, end: number) => {
  const edit = toggleLineComments(text, start, end);
  return {
    text: text.slice(0, edit.blockStart) + edit.replacement + text.slice(edit.blockEnd),
    start: edit.selectionStart,
    end: edit.selectionEnd,
  };
};
{
  const before = '# 🦊\nwhile 1{mint  skill;mint attack;}';
  const after = '# 🦊\nwhile 1 {\n  mint skill;\n  mint attack;\n}\n';
  const at = before.indexOf('mint');
  const next = after.indexOf('mint');
  assert.deepEqual(formattedRange(before, after, at, at), [next, next]);
  assert.deepEqual(formattedRange(before, after, at, at + 11), [next, next + 10]);
  assert.deepEqual(formattedRange(before, after, 0, before.length), [0, after.length]);
  assert.deepEqual(formattedRange(before, after, before.length, before.length), [
    after.length,
    after.length,
  ]);
}
{
  const script = '# 🦊\r\nmint attack;\nmint skill;\r\n';
  const text = script.replaceAll('\r\n', '\n');
  const commented = applyCommentEdit(text, text.indexOf('mint'), text.length);
  assert.equal(
    editedTextareaSource(script, text, commented.text),
    '# 🦊\r\n# mint attack;\n# mint skill;\r\n',
  );
  const more = text.replace('mint attack;', 'mint attack;\nwait(1);');
  const saved = editedTextareaSource(script, text, more);
  assert.equal(saved, '# 🦊\r\nmint attack;\nwait(1);\nmint skill;\r\n');
  assert.equal(editedTextareaSource(saved, more, text), script);
}
{
  const commented = applyCommentEdit('mint attack;', 0, 0);
  assert.deepEqual(commented, { text: '# mint attack;', start: 2, end: 2 });
  assert.deepEqual(applyCommentEdit(commented.text, commented.start, commented.end), {
    text: 'mint attack;',
    start: 0,
    end: 0,
  });
}
{
  const sample = '  if x {\n\n    y;\n  }\nnext;';
  const commented = applyCommentEdit(sample, 2, 19);
  assert.equal(commented.text, '  # if x {\n\n  #   y;\n  # }\nnext;');
  assert.deepEqual(applyCommentEdit(commented.text, commented.start, commented.end), {
    text: sample,
    start: 2,
    end: 19,
  });
}
{
  const slash = applyCommentEdit('  // a\n  //b', 0, 12);
  assert.deepEqual(slash, { text: '  a\n  b', start: 0, end: 7 });
}
{
  const blank = applyCommentEdit('', 0, 0);
  assert.deepEqual(blank, { text: '# ', start: 2, end: 2 });
  assert.deepEqual(applyCommentEdit(blank.text, blank.start, blank.end), {
    text: '',
    start: 0,
    end: 0,
  });
}
