import { transitions } from './script-frequencies';

export const phraseCount = 933;
const start = phraseCount + 9; // The nine escape tags follow the phrases.
const scale = 1 << 16;

// Reserve one slot per symbol so unseen transitions are always encodable.
function cumulative(weights: Uint32Array) {
  const total = weights.reduce((sum, n) => sum + n);
  const cdf = new Uint32Array(weights.length + 1);
  let sum = 0;
  for (let i = 0; i < weights.length; i++) {
    sum += weights[i];
    cdf[i + 1] = i + 1 + Math.floor(((scale - weights.length) * sum) / total);
  }
  return cdf;
}

function model() {
  const rows = new Map<number, number[]>();
  const totals = new Uint32Array(start).fill(2);
  for (const line of transitions.split('\n')) {
    const [context, ...pairs] = line.split(' ').map(Number);
    rows.set(context, pairs);
    for (let i = 0; i < pairs.length; i += 2) totals[pairs[i]] += pairs[i + 1];
  }
  // Mix each row with twelve observations from the overall distribution.
  const total = totals.reduce((sum, n) => sum + n);
  const prior = totals.map((n) => 12 * n);
  const tables = new Map<number, Uint32Array>();
  const fallback = cumulative(prior);
  function distribution(previous: number) {
    const pairs = rows.get(previous);
    if (!pairs) return fallback;
    let table = tables.get(previous);
    if (!table) {
      const weights = prior.slice();
      for (let i = 0; i < pairs.length; i += 2) weights[pairs[i]] += pairs[i + 1] * total;
      table = cumulative(weights);
      tables.set(previous, table);
    }
    return table;
  }

  const indices = cumulative(
    Uint32Array.from({ length: 256 }, (_, i) => 1 + Math.floor(1024 / (i + 1) ** 2)),
  );
  const partners = cumulative(new Uint32Array(28).fill(1));
  const textWeights = new Uint32Array(256).fill(1);
  textWeights.fill(16, 1, 21).fill(8, 48, 58).fill(64, 97, 123);
  textWeights[95] = 64; // Underscore in identifiers.
  const text = cumulative(textWeights);
  function suffix(symbol: number) {
    if (symbol === phraseCount) return null; // Packed decimal digits.
    if (symbol === phraseCount + 1) return indices;
    return symbol === start - 1 ? text : partners;
  }
  return { distribution, suffix };
}

let tables: ReturnType<typeof model> | undefined;

// rANS writes symbols backwards and decodes them in reading order.
export function encodeSymbols(symbols: number[], suffixes: number[][]) {
  const { distribution, suffix } = (tables ??= model());
  const output: number[] = [];
  let state = scale;
  const put = (cdf: Uint32Array, symbol: number) => {
    const low = cdf[symbol];
    const size = cdf[symbol + 1] - low;
    while (state >= size * 256) {
      output.push(state & 255);
      state >>>= 8;
    }
    state = Math.floor(state / size) * scale + (state % size) + low;
  };
  let tail = suffixes.length;
  for (let i = symbols.length - 1; i >= 0; i--) {
    const symbol = symbols[i];
    if (symbol >= phraseCount) {
      const data = suffixes[--tail];
      const cdf = suffix(symbol);
      for (let j = data.length - 1; j >= 0; j--) {
        if (cdf) put(cdf, data[j]);
        else output.push(data[j]);
      }
    }
    put(distribution(symbols[i - 1] ?? start), symbol);
  }
  output.push(state & 255, (state >>> 8) & 255, state >>> 16);
  return Uint8Array.from(output.reverse());
}

export function symbolReader(read: () => number) {
  let state = (read() << 16) | (read() << 8) | read();
  if (state < scale) throw new Error('This script link contains damaged binary data.');
  const { distribution, suffix } = (tables ??= model());
  let previous = start;
  const take = (cdf: Uint32Array) => {
    const slot = state & (scale - 1);
    let low = 0,
      high = cdf.length - 1;
    while (low + 1 < high) {
      const mid = (low + high) >>> 1;
      if (cdf[mid] <= slot) low = mid;
      else high = mid;
    }
    state = (state >>> 16) * (cdf[high] - cdf[low]) + slot - cdf[low];
    while (state < scale) state = (state << 8) | read();
    return low;
  };
  return {
    done: () => state === scale,
    next() {
      previous = take(distribution(previous));
      return previous;
    },
    byte() {
      const cdf = suffix(previous);
      return cdf ? take(cdf) : read();
    },
  };
}
