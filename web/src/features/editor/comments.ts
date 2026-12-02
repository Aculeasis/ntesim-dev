export interface CommentToggleEdit {
  blockStart: number;
  blockEnd: number;
  replacement: string;
  selectionStart: number;
  selectionEnd: number;
}

interface LineEdit {
  line: string;
  origLength: number;
  changeAt: number;
  delta: number;
}

export function toggleLineComments(
  text: string,
  selectionStart: number,
  selectionEnd: number,
): CommentToggleEdit {
  const start = Math.max(0, Math.min(selectionStart, selectionEnd));
  const end = Math.max(start, Math.max(selectionStart, selectionEnd));
  const blockStart = start === 0 ? 0 : text.lastIndexOf('\n', start - 1) + 1;
  const effectiveEnd = end > start && text[end - 1] === '\n' ? end - 1 : end;
  const nextNewline = text.indexOf('\n', effectiveEnd);
  const blockEnd = nextNewline === -1 ? text.length : nextNewline;

  const origLines = text.slice(blockStart, blockEnd).split('\n');
  const nonBlank = origLines.filter((line) => /\S/.test(line));
  const allCommented =
    nonBlank.length > 0
      ? nonBlank.every((line) => /^\s*(?:#|\/\/)/.test(line))
      : origLines.every((line) => /^\s*(?:#|\/\/)/.test(line));
  const targetIndent =
    nonBlank.length > 0 ? Math.min(...nonBlank.map((line) => line.match(/^\s*/)![0].length)) : 0;

  const edits: LineEdit[] = origLines.map((line) => {
    if (allCommented) {
      const match = line.match(/^(\s*)(?:# ?|\/\/ ?)/);
      if (!match) return { line, origLength: line.length, changeAt: 0, delta: 0 };
      const indent = match[1].length;
      const removed = match[0].length - indent;
      return {
        line: match[1] + line.slice(match[0].length),
        origLength: line.length,
        changeAt: indent,
        delta: -removed,
      };
    }
    if (nonBlank.length > 0 && !/\S/.test(line)) {
      return { line, origLength: line.length, changeAt: 0, delta: 0 };
    }
    const col = Math.min(targetIndent, line.length);
    return {
      line: line.slice(0, col) + '# ' + line.slice(col),
      origLength: line.length,
      changeAt: col,
      delta: 2,
    };
  });

  const totalDelta = edits.reduce((sum, edit) => sum + edit.delta, 0);
  const collapsed = start === end;
  const mapOffset = (pos: number, isStart: boolean): number => {
    if (pos < blockStart) return pos;
    if (pos > blockEnd) return pos + totalDelta;
    let cursor = blockStart;
    let deltaBefore = 0;
    for (const edit of edits) {
      if (pos <= cursor + edit.origLength) {
        const col = pos - cursor;
        const shift = collapsed
          ? col >= edit.changeAt
          : isStart
            ? col > edit.changeAt
            : col > edit.changeAt || (col === edit.changeAt && edit.delta > 0 && pos > start);
        const newCol = shift ? Math.max(edit.changeAt, col + edit.delta) : col;
        return cursor + deltaBefore + newCol;
      }
      cursor += edit.origLength + 1;
      deltaBefore += edit.delta;
    }
    return pos + totalDelta;
  };

  return {
    blockStart,
    blockEnd,
    replacement: edits.map((edit) => edit.line).join('\n'),
    selectionStart: mapOffset(start, true),
    selectionEnd: mapOffset(end, false),
  };
}
