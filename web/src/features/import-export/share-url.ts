import { tr } from '../../domain/locale';
import { SCRIPT_PRESETS } from '../../domain/presets';

export const SHARE_URL_LIMIT = 8_192;

export function shareUrl(currentUrl: string, route: 't' | 's', value: string): string {
  const url = new URL(currentUrl);
  url.search = '';
  url.hash = `${route}/${value}`;
  return url.href;
}

export function readShareLink(href: string) {
  const hash = new URL(href).hash;
  if (hash.startsWith('#t/')) {
    const id = hash.slice(3);
    const team = SCRIPT_PRESETS.find((preset) => preset.id === id);
    if (!team) throw new Error(tr('This team link does not match a Team list entry.'));
    return { kind: 'team', id, source: team.source } as const;
  }
  if (hash.startsWith('#s/')) {
    if (href.length > SHARE_URL_LIMIT) throw new Error(tr('This script link is too long.'));
    return { kind: 'script', payload: hash.slice(3) } as const;
  }
  return null;
}
