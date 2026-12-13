// Align unchanged script lines. Bound the matrix for unusually large rewrites.
export function scriptChanges(before: string, after: string) {
  const a = before.split(/\r?\n/),
    b = after.split(/\r?\n/);
  let start = 0,
    endA = a.length,
    endB = b.length;
  while (start < endA && a[start] === b[start]) start++;
  while (endA > start && endB > start && a[endA - 1] === b[endB - 1]) {
    endA--;
    endB--;
  }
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
  const lines: { side: 'A' | 'B'; number: number; value: string }[] = [];
  let i = start,
    j = start;
  while (i < endA || j < endB) {
    if (i < endA && j < endB && a[i] === b[j]) {
      i++;
      j++;
      continue;
    }
    if (i < endA && (j === endB || !matrix || matrix[at(i + 1, j)] >= matrix[at(i, j + 1)])) {
      lines.push({ side: 'A', number: i + 1, value: a[i++] });
    } else lines.push({ side: 'B', number: j + 1, value: b[j++] });
  }
  return lines;
}
