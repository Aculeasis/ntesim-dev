type ChangeLine = {
  side: 'A' | 'B';
  number: number;
  value: string;
  range?: [number, number];
};

function changedRange(a: ArrayLike<string>, b: ArrayLike<string>) {
  let start = 0,
    endA = a.length,
    endB = b.length;
  while (start < endA && a[start] === b[start]) start++;
  while (endA > start && endB > start && a[endA - 1] === b[endB - 1]) {
    endA--;
    endB--;
  }
  return [start, endA, endB] as const;
}

// Highlight whole changed fields, keeping the original spacing and source intact.
function highlight(a: ChangeLine, b: ChangeLine) {
  const x = a.value,
    y = b.value;
  let [start, endX, endY] = changedRange(x, y);
  while (start && !/\s/.test(x[start - 1])) start--;
  while (endX < x.length && !/\s/.test(x[endX])) endX++;
  while (endY < y.length && !/\s/.test(y[endY])) endY++;
  if (endX > start) a.range = [start, endX];
  if (endY > start) b.range = [start, endY];
}

// Align unchanged script lines. Bound the matrix for unusually large rewrites.
export function scriptChanges(before: string, after: string) {
  const a = before.split(/\r?\n/),
    b = after.split(/\r?\n/);
  const [start, endA, endB] = changedRange(a, b);
  const width = endB - start + 1,
    size = width * (endA - start + 1);
  const matrix = size <= 1_000_000 ? new Uint32Array(size) : null;
  const at = (i: number, j: number) => (i - start) * width + j - start;
  if (matrix) {
    for (let i = endA - 1; i >= start; i--)
      for (let j = endB - 1; j >= start; j--)
        matrix[at(i, j)] =
          a[i] === b[j]
            ? 1 + matrix[at(i + 1, j + 1)]
            : Math.max(matrix[at(i + 1, j)], matrix[at(i, j + 1)]);
  }
  const lines: ChangeLine[] = [];
  let block = 0;
  function finishBlock() {
    const mid = (block + lines.length) / 2;
    if (
      Number.isInteger(mid) &&
      mid > block &&
      lines[mid - 1].side === 'A' &&
      lines[mid].side === 'B'
    ) {
      for (let k = 0; k < mid - block; k++) highlight(lines[block + k], lines[mid + k]);
    }
    block = lines.length;
  }
  let i = start,
    j = start;
  while (i < endA || j < endB) {
    if (i < endA && j < endB && a[i] === b[j]) {
      finishBlock();
      i++;
      j++;
      continue;
    }
    if (i < endA && (j === endB || !matrix || matrix[at(i + 1, j)] >= matrix[at(i, j + 1)])) {
      lines.push({ side: 'A', number: i + 1, value: a[i++] });
    } else lines.push({ side: 'B', number: j + 1, value: b[j++] });
  }
  finishBlock();
  return lines;
}
