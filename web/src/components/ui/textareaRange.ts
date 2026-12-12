import type { SourceLocation } from '../../domain/contracts/script';

export function textareaRange(
  source: string,
  location: Pick<SourceLocation, 'offset' | 'length'>,
): [number, number] {
  // HTML textareas normalize line endings. Keep the authored source untouched.
  const offset = (raw: number) => source.slice(0, raw).replace(/\r\n?/g, '\n').length;
  return [offset(location.offset), offset(location.offset + location.length)];
}
