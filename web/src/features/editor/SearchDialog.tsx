import { tr, locale } from '../../domain/locale';
import { ReferenceLink } from '../../components/ui/ReferenceLink';
import { useMemo, useRef, useState } from 'react';
import { Dialog } from '../../components/ui/Dialog';
import { Artwork, Icon } from '../../components/ui/Artwork';
import { buildSearchItems, copiesScriptId, type GalleryFilters } from './snippets';
import { GalleryFilterPanel } from './GalleryFilters';

export function SearchDialog({ category, onClose }: { category: string; onClose: () => void }) {
  const filterable = category === 'characters' || category === 'weapons';
  const copyId = copiesScriptId(category);
  const [expanded, setExpanded] = useState(false);
  const [filters, setFilters] = useState<GalleryFilters>({});
  const selected = Object.values(filters).flat().length;
  const [query, setQuery] = useState(''),
    [feedback, setFeedback] = useState<{
      message: string;
      snippet?: string;
      focusSnippet?: boolean;
    } | null>(null),
    items = useMemo(
      () => buildSearchItems(category, query, filters),
      [category, query, filters, locale],
    );
  const copyAttempt = useRef(0);

  async function copySnippet(name: string, code: string, trigger: HTMLButtonElement) {
    const attempt = ++copyAttempt.current;
    setFeedback(null);
    try {
      await navigator.clipboard.writeText(code);
      if (attempt === copyAttempt.current)
        setFeedback({ message: tr('Copied {0} to clipboard.', copyId ? code : name) });
    } catch {
      if (attempt === copyAttempt.current) {
        setFeedback({
          message: copyId
            ? tr('Clipboard unavailable. Copy the script ID below.')
            : tr('Clipboard unavailable. Copy the snippet below.'),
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
        {filterable && (
          <button
            type="button"
            className="filter-toggle"
            aria-expanded={expanded}
            aria-controls={expanded ? 'gallery-filters' : undefined}
            title={tr('Filters')}
            onClick={() => setExpanded(!expanded)}
          >
            <Icon name="filters" />
            <span>{tr('Filters')}</span>
            {selected > 0 && <strong>{selected}</strong>}
          </button>
        )}
        <button className="dialog-close" aria-label={tr('Close name search')} onClick={onClose}>
          ×
        </button>
      </header>
      {filterable && expanded && (
        <GalleryFilterPanel category={category} filters={filters} onChange={setFilters} />
      )}
      <p id="search-note" className="chart-note" role="status">
        {filterable && <span className="gallery-count">{tr('Results: {0}', items.length)}</span>}
        {feedback?.message ??
          (copyId
            ? tr('Select an item to copy its script ID.')
            : tr('Select a snippet to copy it to the clipboard.'))}{' '}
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
          aria-label={copyId ? tr('Script ID to copy') : tr('Snippet to copy')}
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
              key={x.id ?? x.name}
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
