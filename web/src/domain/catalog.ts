import catalog from '../generated/catalog.json';
export const CATALOG: {
  characters: { id: string; slug: string; name: string; element: string }[];
  weapons: Record<string, string>;
  sets: Record<string, string>;
} = catalog;
