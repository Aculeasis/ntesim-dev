import { tr } from '../../domain/locale';
import { useLayoutEffect, useState, type RefObject } from 'react';

// Search across inline formatting and syntax tokens, but never across unrelated cells or blocks.
function findMatches(reader: HTMLElement, query: string) {
  const matches: Range[] = [];
  if (!query) return matches;
  for (const block of reader.querySelectorAll('p, li, th, td, h3, h4, pre')) {
    const text = block.textContent.toLowerCase();
    let index = text.indexOf(query);
    if (index < 0) continue;
    const walker = document.createTreeWalker(block, NodeFilter.SHOW_TEXT);
    let offset = 0;
    let node = walker.nextNode() as Text;
    const locate = (position: number) => {
      while (offset + node.length < position) {
        offset += node.length;
        node = walker.nextNode() as Text;
      }
      return [node, position - offset] as const;
    };
    while (index >= 0) {
      const match = new Range();
      match.setStart(...locate(index));
      match.setEnd(...locate(index + query.length));
      matches.push(match);
      index = text.indexOf(query, index + query.length);
    }
  }
  return matches;
}

export function ReferenceSearch({ reader }: { reader: RefObject<HTMLElement | null> }) {
  const [matches, setMatches] = useState<Range[]>([]);
  const [current, setCurrent] = useState(0);
  const [query, setQuery] = useState('');
  const move = (by: number) => {
    if (matches.length) setCurrent((current + matches.length + by) % matches.length);
  };

  useLayoutEffect(() => {
    const match = matches[current];
    if (!match) return;
    const article = reader.current!;
    const rect = match.getBoundingClientRect();
    article.scrollTop += rect.top - article.getBoundingClientRect().top - article.clientHeight / 3;
    const cell = match.startContainer.parentElement?.closest<HTMLTableCellElement>('th, td');
    const table = cell?.closest<HTMLElement>('.dsl-table');
    if (table && cell && cell.cellIndex > 0) {
      const bounds = table.getBoundingClientRect();
      const left = bounds.left + cell.closest('tr')!.cells[0].offsetWidth;
      if (rect.left < left || rect.right > bounds.right) table.scrollLeft += rect.left - left - 12;
    }
    if (!CSS.highlights) {
      const selection = window.getSelection();
      selection?.removeAllRanges();
      selection?.addRange(match);
      return () => selection?.removeAllRanges();
    }
    CSS.highlights.set('dsl-match', new Highlight(...matches));
    CSS.highlights.set('dsl-current', new Highlight(match));
    return () => {
      CSS.highlights.delete('dsl-current');
      CSS.highlights.delete('dsl-match');
    };
  }, [matches, current, reader]);

  return (
    <div className="dsl-search">
      <input
        type="search"
        aria-label={tr('Search reference')}
        placeholder={tr('Search reference…')}
        spellCheck={false}
        value={query}
        onChange={(event) => {
          const value = event.target.value;
          setQuery(value);
          setMatches(findMatches(reader.current!, value.trim().toLowerCase()));
          setCurrent(0);
        }}
        onKeyDown={(event) => {
          if (event.key === 'Enter') {
            event.preventDefault();
            event.stopPropagation();
            move(event.shiftKey ? -1 : 1);
          }
        }}
      />
      <span role="status">
        {query.trim() && (matches.length ? `${current + 1} / ${matches.length}` : tr('No results'))}
      </span>
      <button aria-label={tr('Previous match')} disabled={!matches.length} onClick={() => move(-1)}>
        ↑
      </button>
      <button aria-label={tr('Next match')} disabled={!matches.length} onClick={() => move(1)}>
        ↓
      </button>
    </div>
  );
}
