import { teamLabel } from '../../domain/team-list';
import { tr } from '../../domain/locale';
import type { TeamEntry } from '../../domain/contracts/team-list';
import { CompactCharacter } from './CompactCharacter';
import { format } from '../../components/ui/format';

export function TeamListRow({
  entry,
  soloRank,
  busy,
  onSelect,
  onCopy,
}: {
  entry: TeamEntry;
  soloRank?: number;
  busy: boolean;
  onSelect: () => void;
  onCopy: () => void;
}) {
  const label = teamLabel(entry.label);
  const solo = soloRank !== undefined;
  const rank = solo && entry.dps.status === 'ready' ? '#' + soloRank : '';
  return (
    <article
      className="team-list-row"
      data-team-id={entry.id}
      onClick={(event) => {
        if (!busy && event.target instanceof Element && !event.target.closest('.compact-equipment'))
          onSelect();
      }}
    >
      <button
        className="team-row-select"
        disabled={busy}
        aria-label={tr('Load {0}', rank ? rank + ' ' + label : label)}
      >
        {solo ? rank || '–' : <span className="team-row-label">{label}</span>}
      </button>
      <div className="team-row-cards">
        {Array.from({ length: solo ? 1 : 4 }, (_, i) => (
          <CompactCharacter key={i} actor={entry.actors[i]} />
        ))}
      </div>
      <div className="team-row-side">
        <div className="team-row-dps">
          <strong>
            {entry.dps.status === 'ready' ? format(entry.dps.mean) : tr('Unavailable')}
          </strong>
          <small>{entry.dps.status === 'ready' ? 'DPS' : tr('DPS unavailable')}</small>
          {entry.dps.status === 'unavailable' && (
            <small className="team-dps-reason">{entry.dps.reason}</small>
          )}
        </div>
        <button
          type="button"
          className="team-row-copy"
          aria-label={
            solo ? tr('Copy solo link for {0}', label) : tr('Copy team link for {0}', label)
          }
          title={solo ? tr('Copy solo link') : tr('Copy team link')}
          onClick={(event) => {
            event.stopPropagation();
            onCopy();
          }}
        >
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" aria-hidden="true">
            <path
              d="M10 13.5l4-4m-6 5.9-1.3 1.3a3 3 0 0 1-4.2-4.2l4-4a3 3 0 0 1 4.2 0m2.6 7a3 3 0 0 0 4.2 0l4-4a3 3 0 0 0-4.2-4.2L16 8.6"
              stroke="currentColor"
              strokeWidth="1.8"
              strokeLinecap="round"
              transform="rotate(-12 12 12)"
            />
          </svg>
        </button>
      </div>
    </article>
  );
}
