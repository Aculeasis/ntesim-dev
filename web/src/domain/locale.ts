type Labels = Record<string, string>;
export interface LanguagePack {
  game: { characters: Labels; abilities: Labels; weapons: Labels; sets: Labels };
  messages: Labels;
  ui: Labels;
  plurals?: Record<string, Labels>;
  reference?: ReturnType<typeof import('../../reference').buildReference>;
}

export let locale = 'en';
let rules = new Intl.PluralRules(locale);
export let pack: LanguagePack | undefined;
export function setLanguage(code: string, data?: LanguagePack) {
  locale = code;
  rules = new Intl.PluralRules(code);
  pack = data;
}

export function plural(count: number, one: string, other: string) {
  return pack?.plurals?.[other]?.[rules.select(count)] ?? (count === 1 ? one : other);
}

// Mark English labels stored in static tables. Resolve them only when displayed.
export const msg = <T extends string>(source: T) => source;

export function tr(source: string, ...args: unknown[]) {
  const ui = pack?.ui;
  const text = ui && Object.hasOwn(ui, source) ? ui[source] : source;
  return args.length ? text.replace(/\{(\d+)\}/g, (_, i) => String(args[Number(i)])) : text;
}

export const duration = (microseconds: number) =>
  (microseconds / 1e6).toLocaleString(locale, { useGrouping: false, maximumFractionDigits: 6 }) +
  tr('s');

export const fixed = (value: number, digits: number) =>
  value.toLocaleString(locale, {
    useGrouping: false,
    minimumFractionDigits: digits,
    maximumFractionDigits: digits,
  });

// These labels arrive as data or are derived from public IDs.
export const dynamicLabels = [
  'Complete',
  'Loading WebAssembly engine',
  'Verifying retained trials in a fresh Worker',
  'Adler a1 karma grant',
  'Baicang word heal',
  'Blackbird leave malice',
  'Blackbird malice gain',
  'Blackbird malice spend',
  'Blackbird qte malice',
  'Chaos crime gain',
  'Chiz skill stock refill',
  'Daffodil phantom step energy fill',
  'Daffodil resonance granted',
  'Edgar key of truth granted',
  'Hathor power combat exit',
  'Hathor power death',
  'Hathor power gain',
  'Hathor power rejected',
  'Hotori timepiece charge',
  'Shinku fading reason grant',
  'Zankou a2 kindling generated',
  'Target break recovered',
  'Target broken',
  'Blossom',
  'Discord',
  'Hexed',
  'Insight',
  'Non-limited Supports',
  'Quickswap',
  'Remora',
  'Scorch',
  'Stain',
  'Triple Psyche',
  'awakening',
  'level',
  'set',
  'talent',
] as const;
