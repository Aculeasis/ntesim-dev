import { tr } from './locale';
import catalog from '../generated/team-list.json';
import { originalCatalog, CATALOG } from './catalog';
import type { TeamActor, TeamCatalog, TeamEntry } from './contracts/team-list';

export const TEAM_CATALOG: TeamCatalog = catalog as TeamCatalog;
export interface TeamFilters {
  query: string;
  include: string[];
  exclude: string[];
}
export const emptyTeamFilters: TeamFilters = { query: '', include: [], exclude: [] };
export const partyEntries = TEAM_CATALOG.entries.filter((entry) => entry.actors.length > 1);
export const soloRanking = filterTeams(
  TEAM_CATALOG.entries.filter((entry) => entry.actors.length === 1),
  emptyTeamFilters,
);
export function teamCharacterCounts(entries: TeamEntry[]): Map<string, number> {
  const counts = new Map<string, number>();
  for (const entry of entries) {
    for (const id of new Set(entry.actors.map((actor) => actor.character_id))) {
      counts.set(id, (counts.get(id) ?? 0) + 1);
    }
  }
  return counts;
}
export function avatarLabel(gender: NonNullable<TeamActor['gender']>) {
  return gender === 'female' ? tr('Female') : tr('Male');
}
export function filterTeams(entries: TeamEntry[], filters: TeamFilters): TeamEntry[] {
  const terms = filters.query.trim().toLowerCase().split(/\s+/).filter(Boolean);
  return entries
    .filter((entry) => {
      if (!terms.length && !filters.include.length && !filters.exclude.length) return true;
      const ids = entry.actors.map((actor) => actor.character_id);
      const names = [CATALOG, originalCatalog].flatMap((catalog) =>
        ids.map((id) => (catalog.characters.find((c) => c.id === id)?.name ?? id).toLowerCase()),
      );
      const gender = entry.actors.length === 1 && entry.actors[0].gender;
      const variants = gender ? [gender, avatarLabel(gender).toLowerCase()] : [];
      return (
        filters.include.every((id) => ids.includes(id)) &&
        !filters.exclude.some((id) => ids.includes(id)) &&
        terms.every(
          (term) =>
            names.some((name) => name.includes(term)) ||
            variants.some((variant) => variant.startsWith(term)),
        )
      );
    })
    .sort((a, b) => {
      if (a.dps.status !== b.dps.status) return a.dps.status === 'ready' ? -1 : 1;
      const diff =
        a.dps.status === 'ready' && b.dps.status === 'ready' ? b.dps.mean - a.dps.mean : 0;
      return diff || a.id.localeCompare(b.id);
    });
}

export function teamLabel(name: string) {
  return name.replace(/Akane Rin|Non-limited Supports|Triple Psyche|[A-Za-z]+/g, (word) => {
    const i = originalCatalog.characters.findIndex((c) => c.name === word);
    return i < 0 ? tr(word) : CATALOG.characters[i].name;
  });
}
