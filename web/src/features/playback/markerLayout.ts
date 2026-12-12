// Allocate rows in chronological order. At high density a marker opens the
// ordered group of inputs sharing its space, including exact ties.
export function markerLayout(times: number[], horizon: number, width: number, compact = true) {
  const groups: { first: number; row: number; indices: number[] }[] = [];
  const ends: { left: number; group: (typeof groups)[number] }[] = [];
  for (const [index, time] of times.entries()) {
    const left = horizon ? (time * width) / horizon : 0;
    let row = ends.findIndex((e) => left - e.left >= 27);
    if (row < 0) {
      if (compact && ends.length === 2) {
        const latest = ends[0].left > ends[1].left ? ends[0] : ends[1];
        latest.group.indices.push(index);
        continue;
      }
      row = ends.length;
    }
    const group = { first: index, row, indices: [index] };
    groups.push(group);
    ends[row] = { left, group };
  }
  return { groups, count: Math.max(1, ends.length) };
}

export function clipSpan(start: number, end: number, from: number, to: number) {
  const left = Math.max(from, start),
    right = Math.min(to, end);
  if (right <= left) return null;
  return {
    left: ((left - from) / (to - from)) * 100 + '%',
    width: ((right - left) / (to - from)) * 100 + '%',
  };
}
