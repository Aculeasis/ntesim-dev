import { actors, scriptDictionary } from './script-dictionary';
import { encodeSymbols, phraseCount, symbolReader } from './script-rans';

const extended = 240;
const decimal = 247;
const reference = 248;
const selection = 249;
const literal = 255;
const partners = [...actors, 'xiaozhen'];
const utf8 = new TextEncoder();
const decoder = new TextDecoder('utf-8', { fatal: true, ignoreBOM: true });

const digits = '0123456789.smu';

function writeWord(
  packed: number[],
  word: string,
  literals: Map<string, number>,
  decimals: string[],
) {
  if (/^\d/.test(word)) {
    packed.push(decimal);
    const index = decimals.indexOf(word);
    if (index >= 0) {
      packed.push(0xe0 + index);
      return;
    }
    if (decimals.length < 16) decimals.push(word);
    for (let i = 0; i <= word.length; i += 2) {
      const high = i < word.length ? digits.indexOf(word[i]) : 15;
      const low = i + 1 < word.length ? digits.indexOf(word[i + 1]) : 15;
      packed.push((high << 4) | low);
    }
    return;
  }
  if (/^["']/.test(word)) {
    const ids = word
      .slice(1, -1)
      .split(',')
      .map((name) => partners.indexOf(name));
    if (ids.length <= 3 && !ids.includes(-1)) {
      packed.push(selection + (word[0] === '"' ? 0 : 3) + ids.length - 1, ...ids);
      return;
    }
  }
  const id = literals.get(word);
  if (id !== undefined) {
    packed.push(reference, id);
    return;
  }
  if (literals.size < 256) literals.set(word, literals.size);
  const bytes = utf8.encode(word);
  packed.push(literal);
  let n = bytes.length;
  while (n >= 128) {
    packed.push((n & 127) | 128);
    n >>>= 7;
  }
  packed.push(n);
  for (const byte of bytes) packed.push(byte);
}

export function packScript(tokens: readonly string[]) {
  const dictionary = scriptDictionary();
  const byFirst = new Map<string, number[]>();
  dictionary.forEach(([first], code) => {
    if (!byFirst.has(first)) byFirst.set(first, []);
    byFirst.get(first)!.push(code);
  });
  const literals = new Map<string, number>();
  const packed: number[] = [];
  const symbols: number[] = [];
  const suffixes: number[][] = [];
  const decimals: string[] = [];
  let actor = '';
  const words = tokens.map((t) => {
    if (t === actor) return '@';
    if (actors.has(t)) actor = t;
    return t;
  });
  // Overlapping phrases can cost less than the longest match.
  const costs = new Uint32Array(words.length + 1);
  const codes = new Int16Array(words.length).fill(-1);
  for (let i = words.length - 1; i >= 0; i--) {
    costs[i] = costs[i + 1] + words[i].length + 2;
    for (const code of byFirst.get(words[i]) ?? []) {
      const phrase = dictionary[code];
      if (!phrase.every((token, j) => words[i + j] === token)) continue;
      const cost = costs[i + phrase.length] + (code < extended ? 1 : 2);
      if (cost <= costs[i]) {
        costs[i] = cost;
        codes[i] = code;
      }
    }
  }
  for (let i = 0; i < words.length;) {
    const code = codes[i];
    if (code < 0) {
      const start = packed.length;
      writeWord(packed, words[i++], literals, decimals);
      suffixes.push(packed.slice(start + 1));
      symbols.push(phraseCount + packed[start] - decimal);
    } else {
      symbols.push(code);
      if (code < extended) packed.push(code);
      else packed.push(extended + ((code - extended) >>> 8), (code - extended) & 255);
      i += dictionary[code].length;
    }
  }
  return { bytes: Uint8Array.from(packed), ranked: () => encodeSymbols(symbols, suffixes) };
}

export function unpackScript(bytes: Uint8Array, limit: number, ranked = false): string[] {
  const dictionary = scriptDictionary();
  const tokens: string[] = [],
    literals: string[] = [],
    decimals: string[] = [];
  let offset = 0,
    size = 0,
    budget = limit,
    actor = '';
  const damaged = () => new Error('This script link contains damaged binary data.');
  const tooLarge = () => new Error('This script link exceeds the 256 KiB decompression limit.');
  const read = () => {
    if (offset >= bytes.length) throw damaged();
    return bytes[offset++];
  };
  const emit = (text: string) => {
    if (!text) throw damaged();
    size += text.length;
    if (size > limit) throw tooLarge();
    tokens.push(text);
  };
  const reader = ranked ? symbolReader(read) : null;
  const readByte = () => {
    if (--budget < 0) throw tooLarge();
    return reader ? reader.byte() : read();
  };
  while (offset < bytes.length || (reader && !reader.done())) {
    let code = reader ? reader.next() : read();
    const phraseCode = code < (reader ? phraseCount : decimal);
    budget -= phraseCode && code >= extended ? 2 : 1;
    if (budget < 0) throw tooLarge();
    if (phraseCode) {
      if (!reader && code >= extended) code = extended + (code - extended) * 256 + read();
      const phrase = dictionary[code];
      if (!phrase) throw damaged();
      for (const token of phrase) {
        if (actors.has(token)) actor = token;
        emit(token === '@' ? actor : token);
      }
      continue;
    }
    if (reader) code = code - phraseCount + decimal;
    if (code === literal) {
      let length = 0,
        shift = 0,
        byte;
      do {
        if (shift > 14) throw damaged();
        byte = readByte();
        length |= (byte & 127) << shift;
        shift += 7;
      } while (byte & 128);
      if (length > budget) throw tooLarge();
      if ((shift > 7 && byte === 0) || (!reader && length > bytes.length - offset)) throw damaged();
      let word;
      try {
        word = decoder.decode(Uint8Array.from({ length }, readByte));
      } catch {
        throw damaged();
      }
      if (literals.length < 256) literals.push(word);
      emit(word);
      continue;
    }
    if (code === decimal) {
      let pair = readByte();
      if (pair >> 4 === 14) {
        emit(decimals[pair & 15]);
        continue;
      }
      let word = '';
      for (;;) {
        if (pair === 255) break;
        const high = pair >> 4,
          low = pair & 15;
        if (high >= digits.length || low === 14) throw damaged();
        word += digits[high];
        if (low === 15) break;
        word += digits[low];
        pair = readByte();
      }
      if (!/^\d/.test(word)) throw damaged();
      if (decimals.length < 16) decimals.push(word);
      emit(word);
      continue;
    }
    if (code === reference) {
      emit(literals[readByte()]);
      continue;
    }
    const quote = code < selection + 3 ? '"' : "'";
    const names = Array.from({ length: 1 + ((code - selection) % 3) }, () => partners[readByte()]);
    if (names.some((name) => !name)) throw damaged();
    emit(quote + names.join(',') + quote);
  }
  return tokens;
}
