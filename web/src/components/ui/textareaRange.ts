import type { SourceLocation } from '../../domain/contracts/script';

export function textareaRange(
  source: string,
  location: Pick<SourceLocation, 'offset' | 'length'>,
): [number, number] {
  // HTML textareas normalize line endings. Keep the authored source untouched.
  const offset = (raw: number) => source.slice(0, raw).replace(/\r\n?/g, '\n').length;
  return [offset(location.offset), offset(location.offset + location.length)];
}

// Map selections across a whitespace-only edit. Keep a selected word clear of its new indentation.
export function formattedRange(before: string, after: string, start: number, end: number) {
  if (start === before.length) return [after.length, after.length] as const;
  const space = /\p{White_Space}/u;
  let from = 0,
    to = 0;
  const advance = (offset: number) => {
    for (; from < offset; from++) {
      if (before[from] !== after[to]) {
        if (space.test(before[from])) continue;
        while (space.test(after[to])) to++;
      }
      to++;
    }
    return to;
  };
  advance(start);
  if (!space.test(before[start])) while (space.test(after[to])) to++;
  return [to, end === before.length ? after.length : advance(end)] as const;
}

/** Reapply the draft's line endings after an edit in the LF-only textarea. */
export function editedTextareaSource(source: string, before: string, after: string) {
  if (source === before) return after;
  if (before === after) return source;
  const endings = source.match(/\r\n?|\n/g)!;
  const added = (after.match(/\n/g)?.length ?? 0) - endings.length;
  let first = 0;
  if (added) {
    // Keep the unchanged suffix aligned when lines are inserted or removed.
    for (let i = 0; i < before.length && before[i] === after[i]; i++) {
      if (before[i] === '\n') first++;
    }
  }
  let line = 0;
  return after.replace(/\n/g, () => {
    const index = line++;
    if (index < first) return endings[index];
    if (index < first + added) return endings[first - 1] ?? endings[0];
    return endings[index - added];
  });
}
