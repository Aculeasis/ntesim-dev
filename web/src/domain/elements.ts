export const elements = [
  ['NATURE', 'Anima'],
  ['LAKSHANA', 'Lakshana'],
  ['PSYCHE', 'Psyche'],
  ['INCANTATION', 'Incantation'],
  ['CHAOS', 'Chaos'],
  ['COSMOS', 'Cosmos'],
] as const;

export const elementLabels: Record<string, string> = Object.fromEntries(elements);
