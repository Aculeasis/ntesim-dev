import { tr } from '../../domain/locale';
import { SCRIPT_PRESETS } from '../../domain/presets';
import { SHORT_TAGS } from '../../infrastructure/storage/script-payload';

export const SHARE_URL_LIMIT = 8_192;
export type ScriptRoute = 's' | keyof typeof SHORT_TAGS;

export function shareRoute(hash: string) {
  if (hash[0] !== '#' || hash[2] !== '/') return;
  const route = hash[1];
  if (route === 't' || route === 's' || Object.hasOwn(SHORT_TAGS, route))
    return route as 't' | ScriptRoute;
}

export function shareUrl(currentUrl: string, route: 't' | ScriptRoute, value: string): string {
  const url = new URL(currentUrl);
  url.search = '';
  url.hash = `${route}/${value}`;
  return url.href;
}

export function readShareLink(href: string) {
  const hash = new URL(href).hash;
  const route = shareRoute(hash);
  if (route === 't') {
    const id = hash.slice(3);
    const team = SCRIPT_PRESETS.find((preset) => preset.id === id);
    if (!team) throw new Error(tr('This team link does not match a Team list entry.'));
    return { kind: 'team', id, source: team.source } as const;
  }
  if (route) {
    if (href.length > SHARE_URL_LIMIT) throw new Error(tr('This script link is too long.'));
    return { kind: 'script', route, payload: hash.slice(3) } as const;
  }
  return null;
}
