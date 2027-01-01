import { plural, tr } from '../../domain/locale';
import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import { Icon } from '../../components/ui/Artwork';
import { Dialog } from '../../components/ui/Dialog';
import {
  emptyTeamFilters,
  filterTeams,
  partyEntries,
  soloRanking,
  teamCharacterCounts,
  type TeamFilters,
} from '../../domain/team-list';
import { TeamListRow } from './TeamListRow';
import { RosterPicker } from './RosterPicker';
import { ShareLinkNotice, useShareCopy } from '../import-export/ShareLinkNotice';
import { shareUrl } from '../import-export/share-url';

export function TeamListDialog({
  filters,
  onFilters,
  onSelect,
  onClose,
  busy,
}: {
  filters: TeamFilters;
  onFilters: (filters: TeamFilters) => void;
  onSelect: (id: string) => void;
  onClose: () => void;
  busy: boolean;
}) {
  const [picker, setPicker] = useState<'include' | 'exclude' | null>(null);
  const [mode, setMode] = useState<'teams' | 'solo'>('teams');
  const [soloQuery, setSoloQuery] = useState('');
  const solo = mode === 'solo';
  const rows = useRef<HTMLDivElement>(null);
  const scroll = useRef({ teams: 0, solo: 0 });
  useLayoutEffect(() => {
    if (rows.current) rows.current.scrollTop = scroll.current[mode];
  }, [mode]);
  const controls = useRef<HTMLDivElement>(null);
  const share = useShareCopy();
  useEffect(() => {
    const outside = (event: PointerEvent) => {
      if (!controls.current?.contains(event.target as Node)) setPicker(null);
    };
    document.addEventListener('pointerdown', outside);
    return () => document.removeEventListener('pointerdown', outside);
  }, []);
  const entries = solo
    ? filterTeams(soloRanking, { ...emptyTeamFilters, query: soloQuery })
    : filterTeams(partyEntries, filters);
  const hint = solo
    ? busy
      ? tr('· Stop or finish the current execution to load a script.')
      : tr('· Select a character to open the solo rotation')
    : busy
      ? tr('· Stop or finish the current execution to load a team.')
      : tr('· Select a team to open its scenario');
  return (
    <Dialog
      id="team-list-dialog"
      title={tr('Team list')}
      onClose={onClose}
      customHeading
      accessibleTitle
    >
      <div
        className="team-list-content"
        onKeyDown={(event) => {
          if (event.key === 'Escape' && picker) {
            event.preventDefault();
            event.stopPropagation();
            controls.current?.querySelector<HTMLButtonElement>(`[data-filter=${picker}]`)?.focus();
            setPicker(null);
          }
        }}
      >
        <header className="team-list-header">
          <div className="team-list-mode" role="group" aria-label={tr('Ranking')}>
            {(['teams', 'solo'] as const).map((next) => {
              const label = next === 'teams' ? tr('Teams') : tr('Solo DPS');
              return (
                <button
                  key={next}
                  aria-label={label}
                  title={label}
                  aria-pressed={mode === next}
                  onClick={() => {
                    scroll.current[mode] = rows.current?.scrollTop ?? 0;
                    setPicker(null);
                    setMode(next);
                  }}
                >
                  <Icon name={next === 'teams' ? 'party' : 'characters'} />
                </button>
              );
            })}
          </div>
          <input
            type="search"
            aria-label={tr('Search characters')}
            placeholder={tr('Search…')}
            value={solo ? soloQuery : filters.query}
            onChange={(event) => {
              if (solo) setSoloQuery(event.target.value);
              else onFilters({ ...filters, query: event.target.value });
            }}
          />
          <div className="roster-controls" ref={controls}>
            {(['include', 'exclude'] as const).map((mode) => (
              <button
                key={mode}
                data-filter={mode}
                disabled={solo}
                aria-expanded={picker === mode}
                aria-controls="roster-picker"
                onClick={() => setPicker(picker === mode ? null : mode)}
              >
                {mode === 'include' ? tr('Include') : tr('Exclude')}{' '}
                <span className="filter-count">{filters[mode].length}</span>
              </button>
            ))}
            {picker && (
              <RosterPicker
                mode={picker}
                selected={filters[picker]}
                counts={teamCharacterCounts(entries)}
                onChange={(ids) => onFilters({ ...filters, [picker]: ids })}
              />
            )}
          </div>
          <button
            className="dialog-close team-list-close"
            aria-label={tr('Close Team list')}
            onClick={onClose}
          >
            ×
          </button>
        </header>
        <div className="team-list-meta" role="status">
          {solo
            ? tr(
                'Solo DPS · {0} {1}',
                entries.length,
                plural(entries.length, 'character', 'characters'),
              )
            : entries.length + ' ' + plural(entries.length, 'team', 'teams')}
          {' ' + hint}
        </div>
        <div ref={rows} className={solo ? 'team-list-rows solo-rows' : 'team-list-rows'}>
          {entries.map((entry) => (
            <TeamListRow
              key={entry.id}
              entry={entry}
              soloRank={solo ? soloRanking.indexOf(entry) + 1 : undefined}
              busy={busy}
              onSelect={() => {
                if (!busy) onSelect(entry.id);
              }}
              onCopy={() => void share.copy(shareUrl(window.location.href, 't', entry.id))}
            />
          ))}
          {!entries.length && (
            <p className="team-list-empty" role="status">
              {solo
                ? tr('No characters match your search.')
                : tr('No teams match your search and filters.')}
            </p>
          )}
        </div>
      </div>
      <ShareLinkNotice feedback={share.feedback} onDismiss={share.dismiss} />
    </Dialog>
  );
}
