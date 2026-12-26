type Comments = Map<number, { text: string; inline: boolean }[]>;

// Keep literal spelling and token boundaries from crates/content/src/dsl/lexer.rs.
export function scriptTokens(source: string, comments?: Comments): string[] {
  const pattern =
    /\p{White_Space}+|#[^\r\n]*|\/\/[^\r\n]*|"(?:[^"\\]|\\[\s\S])*"|'(?:[^'\\]|\\[\s\S])*'|[a-zA-Z_][a-zA-Z_0-9]*|\d+(?:\.\d+)?(?:us|ms|s)?(?![a-zA-Z_0-9]|\.(?!\.))|\.\.=?|[=!<>]=|&&|\|\||[=+\-*/%!<>;:,.[\](){}]/uy;
  const tokens: string[] = [];
  let inline = false;
  while (pattern.lastIndex < source.length) {
    const match = pattern.exec(source);
    if (!match) throw new Error('Cannot read this script.');
    const text = match[0];
    if (/^\p{White_Space}/u.test(text)) {
      if (/[\r\n]/.test(text)) inline = false;
    } else if (text.startsWith('#') || text.startsWith('//')) {
      if (comments) {
        if (!comments.has(tokens.length)) comments.set(tokens.length, []);
        comments.get(tokens.length)!.push({ text, inline });
      }
      inline = false;
    } else {
      tokens.push(text);
      inline = true;
    }
  }
  return tokens;
}

const controls = new Set(['if', 'while', 'repeat', 'in']);
const bindings = new Set(['let', 'const', 'set', 'for']);
const prefix = new Set('( [ , = == != < > <= >= && || + - * / % ! .. ..='.split(' '));
const joinLeft = new Set([',', ';', ')', ']', ':', '[', '..', '..=']);
const joinRight = new Set(['(', '[', ':', '.', '!', '..', '..=']);

type Line = { text: string; head?: string; end?: string; inline?: boolean };

function scriptLines(tokens: readonly string[], comments: Comments) {
  const lines: Line[] = [];
  let start = 0;
  let previous = '';
  let forSeparators = 0;
  let brackets = 0;
  let tight = false;
  let line = '';
  for (let i = 0; i <= tokens.length; i++) {
    const token = tokens[i],
      prev = tokens[i - 1],
      next = tokens[i + 1];
    const first = i === start;
    const head = tokens[start];
    const notes = comments.get(i);
    if (line && (notes || token === '}')) {
      lines.push({ text: line });
      line = '';
    }
    if (notes?.[0].inline) lines.push(notes[0]);
    if (first && i && token && prev !== '{' && token !== '}') {
      const swap = next === 'swap' && previous !== 'swap' && tokens[i + 3] !== '}';
      if (
        next === 'char' ||
        (token === 'target' && previous !== 'target') ||
        previous === 'active' ||
        swap
      ) {
        lines.push({ text: '' });
      }
    }
    if (notes) {
      for (const note of notes) if (!note.inline) lines.push(note);
    }
    if (!token) break;

    if (first && token === 'for' && next === 'let') forSeparators = 2;
    const assignment = bindings.has(head) || tokens[start + 1] === '=';
    const keyEquals = token === '=' && !assignment;
    const params = token === '+' && next === 'params';
    const unary =
      (token === '-' || token === '+') && (first || prefix.has(prev) || controls.has(prev));
    const level = token === '/' && tokens[i - 3] === 'lvl' && tokens[i - 2] === '=';
    const join =
      tight ||
      level ||
      keyEquals ||
      joinLeft.has(token) ||
      (token === '%' && next === '=') ||
      ((token === '(' || token === '.') && /^[a-zA-Z_]/.test(prev) && !controls.has(prev));

    if (line && !join) line += ' ';
    line += token;
    if (token === '[') brackets++;
    if (token === ']') brackets--;
    tight =
      level ||
      keyEquals ||
      params ||
      unary ||
      joinRight.has(token) ||
      (token === ',' && (brackets > 0 || tokens[start + 1] === 'char'));

    if (token === ';' && forSeparators) forSeparators--;
    else if (token === ';' || token === '{' || token === '}') {
      lines.push({ text: line, head, end: token });
      previous = tokens[start + 1] === 'swap' ? 'swap' : head;
      start = i + 1;
      line = '';
    }
  }
  if (line) lines.push({ text: line });
  return lines;
}

function compactBlock(lines: Line[], start: number, header: string) {
  const branch = lines[start].head === 'if' || lines[start].head === 'else';
  let end = start + 1;
  if (lines[end]?.end === ';') end++;
  if (branch && lines[end]?.end === ';') end++;
  if (lines[end]?.end !== '}') return;

  const body = lines
    .slice(start + 1, end)
    .map((line) => line.text)
    .join(' ');
  const text = header + (body ? ' ' + body + ' ' : '') + '}';
  if (text.length <= 88 && !/[\r\n]/.test(text)) return { text, end };
}

export function formatScript(input: string | readonly string[]): string {
  const comments: Comments = new Map();
  const tokens = typeof input === 'string' ? scriptTokens(input, comments) : input;
  const lines = scriptLines(tokens, comments);
  let output = '';
  let depth = 0;
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];
    if (line.end === '}') depth = Math.max(0, depth - 1);
    let text = line.text ? '  '.repeat(depth) + line.text : '';
    if (line.end === '}' && lines[i + 1]?.head === 'else') {
      text += ' ' + lines[++i].text;
    }
    if (lines[i].end === '{') {
      const compact = compactBlock(lines, i, text);
      if (compact) {
        text = compact.text;
        i = compact.end;
      } else depth++;
    }
    if (line.inline) output += '  ' + line.text;
    else output += (output ? '\n' : '') + text;
    // Match the Rust lexer's limit in UTF-16 code units.
    if (output.length >= 200_000) throw new Error('Formatted script is too large.');
  }
  if (output) output += '\n';
  const check = scriptTokens(output);
  if (check.length !== tokens.length || check.some((text, i) => text !== tokens[i])) {
    throw new Error('Cannot format this script safely.');
  }
  return output;
}
