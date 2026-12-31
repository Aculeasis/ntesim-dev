export interface SearchItem {
  name: string;
  original?: string;
  id?: string;
  category?: string;
  description: string;
  code: string;
}
import { tr } from '../../domain/locale';
import { CATALOG, originalCatalog, weaponTraits } from '../../domain/catalog';

const CONTEMPLATIVE_CAT_EQUIPMENT = 'chiz add weapon=fork_mamen refine=1 fons=1000000;';

function railsTarget(hp: number, ...weaknesses: string[]) {
  return `target lvl=90 hp=${hp} def=1080 original_atk=2726
  resist%=0.3 ${weaknesses.map((key) => key + '%=0.1').join(' ')}
  boss=true break_gauge=50 broken_duration=10s;`;
}

export const CODE_SNIPPETS: Record<string, [string, string][]> = {
  actions: [
    ['attack', 'mint attack:2;'],
    ['skill / burst', 'mint skill, burst;'],
    ['swap', 'sakiri swap;'],
    ['special / aim', 'nanally special, attack:4;'],
    ['dash / critical dodge', 'sakiri dash[critical=true], skill;'],
    ['Silent Garden Arc (Camellia Society)', 'baicang arc;'],
    ['Lacrimosa forms', 'lacrimosa special, attack:5, special, attack:5;'],
    ['wait', 'wait(0.5);'],
    ['delay', 'delay(20ms);'],
    ['Set Cycle energy', 'set mint.res.cycle = 100;'],
    ['repeat', 'repeat 2 {\n  mint attack:5;\n  wait(0.5);\n}'],
    ['for range', 'for i in 0..6 {\n  mint attack;\n  wait(0.5 + i * 0.1);\n}'],
    ['condition', 'if .time < 10 {\n  mint attack;\n}'],
    ['conditional loop', 'while .time < 15 {\n  mint attack;\n  wait(0.5);\n}'],
  ],
  stats: [
    ['Equipment stats', 'mint add stats hp=5600 atk=1168.15 cr%=0.52 cd%=0.44;'],
    ['Additive stats', 'mint add stats atk=100 atk%=0.1 cr%=0.0331*2;'],
    ['Party stats', 'party add stats cr%=0.04;'],
    ['Mental bonus', 'fadia add stats mental%=0.1;'],
    [
      'Combat modifiers',
      'mint add stats attack_dmg%=0.2 skill_dmg%=0.2 burst_dmg%=0.3 summon_dmg%=0.15;',
    ],
    ['Resistance penetration', 'mint add stats resist_pen%=0.25 mental_pen%=0;'],
    ['Shield bonus', 'adler add stats shield%=0.1;'],
    ['Cycle and Break Intensity', 'zero add stats ci=168; daffodil add stats bi=168;'],
    ['Element bonus', 'mint add stats anima%=0.1;'],
    ['Starting energy', 'mint char lvl=80/80 awakening=0 talent=8 +params=[start_energy=50];'],
    ['Simulation options', 'options iteration=1000 duration=20 seed=42;'],
    ['Contemplative Cat Fons', CONTEMPLATIVE_CAT_EQUIPMENT],
  ],
  targets: [
    ['Dummy target', 'target lvl=80 hp=10000000 resist%=0.2;'],
    ['Boss assumption', 'target lvl=80 hp=10000000 resist%=0.2 boss=true;'],
    [
      'Breakable dummy',
      'target lvl=80 hp=10000000 resist%=0.2\n  break_gauge=30 broken_duration=10s;',
    ],
    ['Force Break on t0', 'set target.t0.break_gauge = 0;'],
    ['Mammon · Heart Circle · Stage 12', railsTarget(5_461_864, 'cosmos', 'chaos')],
    ['Serenetti · Heart Circle · Stage 12', railsTarget(5_461_864, 'chaos', 'psyche', 'mental')],
    ['Morphix · Frozen Circle · Stage 12', railsTarget(4_930_440, 'psyche', 'lakshana')],
    ['Tomato Devil · Sunset Circle · Stage 12', railsTarget(3_655_302, 'anima', 'incantation')],
    ['Nestbound Bird · Whisper Circle · Stage 12', railsTarget(3_233_537, 'cosmos', 'lakshana')],
  ],
};

export type GalleryFilters = Partial<Record<'rarity' | 'element' | 'role' | 'group', string[]>>;

type GalleryTraits = { rarity: string; group: string; element?: string; role?: string };

function matchesFilters(traits: GalleryTraits, filters: GalleryFilters) {
  const matches = (key: keyof GalleryFilters) => {
    const values = filters[key];
    const value = traits[key];
    return !values?.length || (value !== undefined && values.includes(value));
  };
  return matches('rarity') && matches('group') && matches('element') && matches('role');
}

export function hasGalleryMatches(category: 'characters' | 'weapons', filters: GalleryFilters) {
  const entries = category === 'characters' ? CATALOG.characters : Object.values(weaponTraits);
  return entries.some((entry) => matchesFilters(entry, filters));
}

export function buildSearchItems(
  category: string,
  query = '',
  filters: GalleryFilters = {},
): SearchItem[] {
  const q = query.toLowerCase();
  let items: SearchItem[] = [];

  if (category === 'characters') {
    items = CATALOG.characters
      .filter((c) => matchesFilters(c, filters))
      .map((c) => ({
        name: c.name,
        original: originalCatalog.characters.find((x) => x.id === c.id)?.name,
        description: `${tr(c.element)} · ${c.slug}`,
        id: c.slug,
        category,
        code: `${c.slug} char lvl=80/80 awakening=0 talent=8;`,
      }));
  } else if (category === 'weapons' || category === 'cartridges') {
    const source = category === 'weapons' ? CATALOG.weapons : CATALOG.sets;
    items = Object.entries(source)
      .filter(([id]) => category !== 'weapons' || matchesFilters(weaponTraits[id], filters))
      .map(([id, name]) => {
        const scriptId =
          category === 'weapons'
            ? id.slice('weapon:'.length)
            : originalCatalog.sets[id].toLowerCase().replace(/[^a-z0-9]/g, '');
        const equipment =
          category === 'weapons' ? `weapon=${scriptId} refine=5` : `cartridge=${scriptId} count=4`;
        const wearer = id === 'weapon:fork_nitsa' ? 'nitsa' : 'mint';
        const code =
          id === 'weapon:fork_mamen' ? CONTEMPLATIVE_CAT_EQUIPMENT : `${wearer} add ${equipment};`;
        return {
          name,
          original: originalCatalog.weapons[id] ?? originalCatalog.sets[id],
          id,
          category,
          description: scriptId,
          code,
        };
      });
  } else {
    items = (CODE_SNIPPETS[category] || []).map(([name, code]) => ({
      name: tr(name),
      original: name,
      code,
      description: code,
    }));
  }

  const results = items.filter((x) =>
    [x.name, x.original, x.description, x.id].join(' ').toLowerCase().includes(q),
  );
  if (category === 'characters' || category === 'weapons' || category === 'cartridges') {
    results.sort((a, b) => a.name.localeCompare(b.name));
  }
  return results;
}
