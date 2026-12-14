import { tr, locale } from '../../domain/locale';
import { ReferenceLink } from '../../components/ui/ReferenceLink';
import { useMemo, useRef, useState } from 'react';
import { Dialog } from '../../components/ui/Dialog';
import { Artwork } from '../../components/ui/Artwork';
import { buildSearchItems } from './snippets';
export function SearchDialog({ category, onClose }: { category: string; onClose: () => void }) {
  const [query, setQuery] = useState(''),
    [feedback, setFeedback] = useState<{
      message: string;
      snippet?: string;
      focusSnippet?: boolean;
    } | null>(null),
    items = useMemo(() => buildSearchItems(category, query), [category, query, locale]);
  const copyAttempt = useRef(0);

  async function copySnippet(name: string, code: string, trigger: HTMLButtonElement) {
    const attempt = ++copyAttempt.current;
    setFeedback(null);
    try {
      await navigator.clipboard.writeText(code);
      if (attempt === copyAttempt.current)
        setFeedback({ message: tr('Copied {0} to clipboard.', name) });
    } catch {
      if (attempt === copyAttempt.current) {
        setFeedback({
          message: tr('Clipboard unavailable. Copy the snippet below.'),
          snippet: code,
          focusSnippet: document.activeElement === trigger,
        });
      }
    }
  }

  return (
    <Dialog
      id="search-dialog"
      title={tr(category[0].toUpperCase() + category.slice(1))}
      onClose={onClose}
      customHeading
      accessibleTitle
    >
      <header className="search-dialog-header">
        <input
          type="search"
          id="reference-search"
          aria-label={tr('Search names')}
          placeholder={tr('Search…')}
          autoFocus
          value={query}
          onChange={(e) => setQuery(e.target.value)}
        />
        <button className="dialog-close" aria-label={tr('Close name search')} onClick={onClose}>
          ×
        </button>
      </header>
      <p id="search-note" className="chart-note" role="status">
        {feedback?.message ?? tr('Select a snippet to copy it to the clipboard.')}{' '}
        <ReferenceLink
          section={
            category === 'characters'
              ? 'characters-and-equipment'
              : category === 'targets'
                ? 'targets'
                : category === 'actions'
                  ? 'actions'
                  : category === 'stats'
                    ? 'additional-stats'
                    : 'weapons-and-cartridges'
          }
        >
          {tr('Syntax guide')}
        </ReferenceLink>
      </p>
      {feedback?.snippet && (
        <textarea
          id="search-copy-content"
          aria-label={tr('Snippet to copy')}
          value={feedback.snippet}
          readOnly
          spellCheck={false}
          autoFocus={feedback.focusSnippet}
          onFocus={(event) => event.currentTarget.select()}
        />
      )}
      <div id="reference-list" className="reference-gallery">
        {items.length ? (
          items.map((x, i) => (
            <button
              className="reference-item"
              type="button"
              key={i}
              data-entry={i}
              onClick={(event) => void copySnippet(x.name, x.code, event.currentTarget)}
            >
              {x.category && <Artwork category={x.category} id={x.id} alt={x.name} />}
              <strong>{x.name}</strong>
              <small>{x.description}</small>
            </button>
          ))
        ) : (
          <p>{tr('No matching names.')}</p>
        )}
      </div>
    </Dialog>
  );
}
