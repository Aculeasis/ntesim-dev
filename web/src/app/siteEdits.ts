import { SCRIPT_FILE_LIMIT } from '../infrastructure/storage/report-limits';

type Edit = { find: string; replace: string };

export const edits = {
  type: 'array',
  minItems: 1,
  items: {
    type: 'object',
    properties: {
      find: {
        type: 'string',
        minLength: 1,
        description: 'Exact unique text in the original draft.',
      },
      replace: {
        type: 'string',
        description: 'Literal replacement. Use an empty string to delete.',
      },
    },
    required: ['find', 'replace'],
    additionalProperties: false,
  },
};

function isEdit(value: unknown): value is Edit {
  return (
    !!value &&
    typeof value === 'object' &&
    !Array.isArray(value) &&
    Object.keys(value).length === 2 &&
    'find' in value &&
    typeof value.find === 'string' &&
    value.find.length > 0 &&
    'replace' in value &&
    typeof value.replace === 'string'
  );
}

export function tooLarge(source: string) {
  return (
    source.length > SCRIPT_FILE_LIMIT || new TextEncoder().encode(source).length > SCRIPT_FILE_LIMIT
  );
}

export function editSource(source: string, input: unknown[]) {
  if (!input.every(isEdit))
    return {
      error: 'Supply at least one literal find and replace pair with a nonempty find string.',
    };
  const spans = [];
  for (const [i, { find, replace }] of input.entries()) {
    const start = source.indexOf(find);
    if (start < 0) return { error: `Edit ${i + 1} did not match the draft.` };
    if (source.indexOf(find, start + 1) >= 0)
      return { error: `Edit ${i + 1} matched more than once. Include surrounding text.` };
    spans.push({ start, end: start + find.length, replace });
  }
  spans.sort((a, b) => a.start - b.start);
  const parts: string[] = [];
  let cursor = 0;
  for (const { start, end, replace } of spans) {
    if (start < cursor) return { error: 'Edits overlap in the original draft.' };
    parts.push(source.slice(cursor, start), replace);
    cursor = end;
  }
  parts.push(source.slice(cursor));
  if (parts.reduce((length, part) => length + part.length, 0) > SCRIPT_FILE_LIMIT)
    return { error: 'Script exceeds 50 MB.' };
  const draft = parts.join('');
  return tooLarge(draft) ? { error: 'Script exceeds 50 MB.' } : { source: draft };
}
