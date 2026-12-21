import catalog from '../generated/catalog.json';
import type { LanguagePack } from './locale';
export let CATALOG: {
  characters: typeof catalog.characters;
  weapons: Record<string, string>;
  sets: Record<string, string>;
} = catalog;
export const weaponTraits: Record<string, { rarity: string; group: string }> = catalog.weaponTraits;

function translatedNames(source: Record<string, string>, translated: Record<string, string>) {
  // A translation may still contain items removed from the current catalog.
  return Object.fromEntries(
    Object.entries(source).map(([id, name]) => [id, translated[id] ?? name]),
  );
}

export function updateCatalog(data?: LanguagePack) {
  CATALOG = data
    ? {
        characters: catalog.characters.map((c) => ({
          ...c,
          name: data.game.characters[c.id] ?? c.name,
        })),
        weapons: translatedNames(catalog.weapons, data.game.weapons),
        sets: translatedNames(catalog.sets, data.game.sets),
      }
    : catalog;
}
export const originalCatalog: typeof CATALOG = catalog;
