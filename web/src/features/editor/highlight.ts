export interface HighlightToken {
  text: string;
  type?: string;
}
const words = new Set(
  'options char add stats weapon cartridge target active incoming dummy interrupt combat hurt every set let const if else while for in repeat break continue true false attack skill burst swap special dash arc jump plunge'.split(
    ' ',
  ),
);
const stats = new Set(
  'hp atk def cr% cd% ce% dmg% heal% mental% shield% atk% hp% def% resist% anima% chaos% cosmos% incantation% lakshana% psyche% break_gauge max_break_gauge broken_duration discord_fraction% airtime height_bonus% stamina_use_efficiency% start_hp% ci bi iteration duration seed start_fons max_hp crit awakening talent refine lvl count'.split(
    ' ',
  ),
);
export function highlightTokens(source: string): HighlightToken[] {
  const pattern =
    /(#[^\n]*|\/\/[^\n]*|"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'|\b\d+(?:\.\d+)?(?:us|ms|s)?\b|[a-zA-Z_][a-zA-Z_0-9]*%?)/g;
  const result: HighlightToken[] = [];
  let cursor = 0;
  for (const m of source.matchAll(pattern)) {
    result.push({ text: source.slice(cursor, m.index) });
    const text = m[0];
    const type =
      text.startsWith('#') || text.startsWith('//')
        ? 'comment'
        : /^['"]/.test(text)
          ? 'string'
          : /^\d/.test(text)
            ? 'number'
            : words.has(text)
              ? 'keyword'
              : stats.has(text)
                ? 'stat'
                : /^\s*\(/.test(source.slice(m.index + text.length))
                  ? 'function'
                  : 'identifier';
    result.push({ text, type });
    cursor = m.index + text.length;
  }
  result.push({ text: source.slice(cursor) + '\n' });
  return result;
}
