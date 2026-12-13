import type { PartyInspection } from './contracts/script';
import { english } from './localization';

export const nameLimit = 120;

export function cleanName(value: string) {
  const text = value
    .replace(/[<>\p{Cc}\p{Cf}\p{Cs}]/gu, ' ')
    .replace(/\s+/gu, ' ')
    .trim();
  return [...text].slice(0, nameLimit).join('').trimEnd();
}

export function uniqueName(value: string, others: readonly { name: string }[]) {
  const base = cleanName(value) || 'Untitled';
  const used = new Set(others.map((s) => s.name));
  let name = base;
  for (let n = 2; used.has(name); n++) {
    const suffix = ' (' + n + ')';
    name =
      [...base]
        .slice(0, nameLimit - suffix.length)
        .join('')
        .trimEnd() + suffix;
  }
  return name;
}

export function partyName(party: PartyInspection | null) {
  return party?.actors.map((a) => english.character(a.character_id)).join(' / ') || 'Untitled';
}

// Only inspect the comment header. Later lines may belong to a multiline DSL string.
export function nameTag(source: string) {
  if (!source.includes('#@name')) return;
  for (const line of source.matchAll(/[^\n]*(?:\n|$)/g)) {
    if (!/^[ \t]*(?:#|\/\/|\r?\n|$)/.test(line[0])) break;
    const match = /^([ \t]*#@name[ \t]*=[ \t]*)("[^\r\n]*")[ \t]*\r?\n?$/.exec(line[0]);
    if (!match) continue;
    try {
      const name = cleanName(JSON.parse(match[2]));
      if (!name) continue;
      const start = line.index!;
      const value = start + match[1].length;
      return { name, start, value, end: value + match[2].length, next: start + line[0].length };
    } catch {
      // A malformed tag remains an ordinary comment.
    }
  }
}

export function renameSource(source: string, title: string) {
  const tag = nameTag(source);
  if (!tag) return source;
  return source.slice(0, tag.value) + JSON.stringify(cleanName(title)) + source.slice(tag.end);
}

export function withoutName(source: string) {
  const tag = nameTag(source);
  if (!tag) return source;
  return source.slice(0, tag.start) + source.slice(tag.next);
}
