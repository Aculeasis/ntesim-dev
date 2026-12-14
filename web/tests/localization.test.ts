import assert from 'node:assert/strict';
import { Localization, english, activateLanguage, display } from '../src/domain/localization';
import { duration, tr, plural } from '../src/domain/locale';
import { CATALOG, originalCatalog } from '../src/domain/catalog';
import { resources } from '../src/features/playback/inspection';
import { buildSearchItems } from '../src/features/editor/snippets';
assert.equal(new Localization('unsupported').locale, 'en');
assert.equal(english.character('unknown'), 'unknown');
assert.equal(english.skill('unknown'), 'unknown');
assert.equal(english.text('unknown'), 'unknown');
const first = buildSearchItems('cartridges')[0];
activateLanguage('ru', {
  game: {
    characters: { 'character:1019': 'Минт' },
    abilities: {},
    weapons: {},
    sets: { [first.id!]: 'Комплект', retired: 'Удалён' },
  },
  ui: {
    'Run {0}': 'Запуск {0}',
    s: 'с',
    'String Energy': 'Струнная энергия',
    Malice: 'Злоба',
    Kindling: 'Разжигание',
    Imagination: 'Воображение',
  },
  plurals: { hits: { one: 'удар', few: 'удара', many: 'ударов' } },
  messages: {},
});
assert.equal(display.character('mint'), 'Минт');
assert.equal(buildSearchItems('cartridges', 'Комплект')[0].code, first.code);
assert.equal(buildSearchItems('cartridges', first.name)[0].code, first.code);
assert.equal(buildSearchItems('cartridges', 'Удалён').length, 0);
assert.equal(display.character(1075), english.character(1075));
assert.equal(display.text('break_damage'), english.text('break_damage'));
assert.equal(CATALOG.characters.find((c) => c.slug === 'mint')?.name, 'Минт');
assert.equal(originalCatalog.characters.find((c) => c.slug === 'mint')?.name, 'Mint');
assert.deepEqual(resources({ fractional_resources: { 'blackbird.malice': { current: '5/2' } } }), [
  ['Злоба', '2,5'],
]);
assert.deepEqual(
  resources({}, { string: '30/1', kindling: '0/1', moon: '1/1', connection: '2/1' }),
  [
    ['Струнная энергия', '30'],
    ['Разжигание', '0'],
    ['Воображение', '1'],
    ['Connection Strength', '2'],
  ],
);
assert.equal(tr('Run {0}', 7), 'Запуск 7');
assert.equal(duration(250001), '0,250001с');
assert.equal(tr('Untranslated {0}', 7), 'Untranslated 7');
assert.deepEqual(
  [1, 2, 5, 11, 21].map((n) => plural(n, 'hit', 'hits')),
  ['удар', 'удара', 'ударов', 'ударов', 'удар'],
);
activateLanguage('en');
assert.equal(display, english);
assert.equal(CATALOG, originalCatalog);
assert.equal(tr('Run {0}', 7), 'Run 7');
assert.equal(duration(250001), '0.250001s');
console.log('Language switching, localized resources, search and fallback behavior verified');
