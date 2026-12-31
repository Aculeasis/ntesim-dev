export interface HighlightToken {
  text: string;
  type?: string;
}
const words = new Set(
  'options char add stats party weapon cartridge target active incoming dummy interrupt combat hurt every set let const if else while for in repeat break continue true false attack skill burst swap special dash arc jump plunge'.split(
    ' ',
  ),
);
const stats = new Set(
  'hp atk def cr% cd% ce% dmg% heal% mental% shield% atk% hp% def% resist% anima% chaos% cosmos% incantation% lakshana% psyche% attack_dmg% skill_dmg% burst_dmg% summon_dmg% resist_pen% anima_pen% chaos_pen% cosmos_pen% incantation_pen% lakshana_pen% psyche_pen% mental_pen% break_gauge max_break_gauge broken_duration discord_fraction% airtime height_bonus% stamina_use_efficiency% start_hp% ci bi iteration duration seed max_hp crit awakening talent refine lvl count fons'.split(
    ' ',
  ),
);
export const MAX_HIGHLIGHT_TOKENS = 4096;

function stringEnd(source: string, start: number): number {
  const quote = source[start];
  let end = start + 1;
  while (end < source.length) {
    const character = source[end++];
    if (character === quote) return end;
    if (character === '\\' && end < source.length) end++;
  }
  return end;
}

export function highlightTokens(source: string): HighlightToken[] {
  const pattern = /#[^\n]*|\/\/[^\n]*|\b\d+(?:\.\d+)?(?:us|ms|s)?\b|[a-zA-Z_][a-zA-Z_0-9]*%?/y;
  const functionCall = /\s*\(/y;
  const result: HighlightToken[] = [];
  let cursor = 0;
  let plainStart = 0;
  let highlighted = 0;
  while (cursor < source.length) {
    const start = cursor;
    const first = source[start];
    let text: string;
    let type: string;
    if (first === '"' || first === "'") {
      cursor = stringEnd(source, start);
      text = source.slice(start, cursor);
      type = 'string';
    } else {
      pattern.lastIndex = start;
      const match = pattern.exec(source);
      if (!match) {
        cursor++;
        continue;
      }
      cursor = pattern.lastIndex;
      text = match[0];
      functionCall.lastIndex = cursor;
      if (first === '#' || first === '/') type = 'comment';
      else if (/^\d/.test(text)) type = 'number';
      else if (words.has(text)) type = 'keyword';
      else if (stats.has(text)) type = 'stat';
      else type = functionCall.test(source) ? 'function' : 'identifier';
    }

    if (highlighted === MAX_HIGHLIGHT_TOKENS) return [{ text: source + '\n' }];
    highlighted++;
    if (plainStart < start) result.push({ text: source.slice(plainStart, start) });
    result.push({ text, type });
    plainStart = cursor;
  }
  result.push({ text: source.slice(plainStart) + '\n' });
  return result;
}
