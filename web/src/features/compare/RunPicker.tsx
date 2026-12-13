import { useEffect, useRef, useState } from 'react';
import { format } from '../../components/ui/format';
import { english } from '../../domain/localization';
import { mismatch } from '../../domain/reports/comparison';
import type { HistoryState } from './useHistory';
import { Badge, Faces, Glyph, percent, tone } from './parts';

const when = new Intl.DateTimeFormat('en-GB', {
  day: 'numeric',
  month: 'short',
  hour: '2-digit',
  minute: '2-digit',
});

export function RunPicker({ history, side }: { history: HistoryState; side: 'A' | 'B' }) {
  const { a, b, rows, following } = history;
  const baseline = side === 'A',
    current = baseline ? a : b;
  const trigger = useRef<HTMLButtonElement>(null),
    root = useRef<HTMLDivElement>(null);
  const [open, setOpen] = useState(false);
  const [query, search] = useState('');
  const [compatible, filter] = useState(true);
  const [limit, more] = useState(40);
  function close() {
    setOpen(false);
    trigger.current?.focus({ preventScroll: true });
  }
  useEffect(() => {
    if (!open) return;
    const outside = (e: PointerEvent) => {
      if (!root.current?.contains(e.target as Node)) setOpen(false);
    };
    document.addEventListener('pointerdown', outside);
    return () => document.removeEventListener('pointerdown', outside);
  }, [open]);
  const needle = query.trim().toLowerCase();
  const found = open
    ? rows.filter(
        (row) =>
          (baseline || !compatible || !a || !mismatch(a, row)) &&
          (!needle ||
            [row.name, '#' + row.id, ...row.team.map((id) => english.character(id))]
              .join(' ')
              .toLowerCase()
              .includes(needle)),
      )
    : [];
  return (
    <div
      ref={root}
      className={'run-picker side' + side}
      onKeyDown={(e) => {
        if (open && e.key === 'Escape') {
          e.preventDefault();
          close();
        }
      }}
      onBlur={(e) => {
        if (e.relatedTarget && !e.currentTarget.contains(e.relatedTarget)) setOpen(false);
      }}
    >
      <button
        ref={trigger}
        className="picker"
        id={'choose-' + side}
        aria-expanded={open}
        aria-controls={open ? 'history-' + side : undefined}
        onClick={() => {
          search('');
          more(40);
          setOpen(!open);
        }}
      >
        <Badge side={side} />
        <span className="run-copy">
          <small>{baseline ? 'Pinned baseline' : following ? 'Current run' : 'Selected run'}</small>
          <strong title={current?.name}>
            {current?.name ?? (baseline ? 'Choose baseline' : 'Choose another run')}
          </strong>
          {current && <em>#{current.id}</em>}
        </span>
        {current && <Faces team={current.team} />}
        <Glyph name="down" />
      </button>
      {open && (
        <div className="rec-pop" id={'history-' + side}>
          <div className="rec-head">
            <h2>Run history</h2>
            <label className="rec-search">
              <Glyph name="search" />
              <input
                type="search"
                autoFocus
                aria-label="Find a run"
                placeholder="Find a run"
                value={query}
                onChange={(e) => {
                  search(e.target.value);
                  more(40);
                }}
              />
            </label>
          </div>
          {!baseline && (
            <button
              className="rec-follow"
              role="switch"
              aria-checked={following}
              disabled={following && !b}
              onClick={() => void history.selectB(following && b ? b.id : null)}
            >
              <Glyph name="refresh" />
              Follow latest completed run
              <i />
            </button>
          )}
          <div className="rec-label">
            <span>Most recent</span>
            <span>Mean DPS</span>
            {!baseline && a && <span>vs A · #{a.id}</span>}
          </div>
          <div className="rec-rows" key={query + compatible}>
            {found.slice(0, limit).map((row) => {
              const selected = row === current,
                opposite = row === (baseline ? b : a);
              const issue = !baseline && a ? mismatch(a, row) : null;
              return (
                <button
                  key={row.id}
                  className={'rec-row' + (selected ? ' selected' : opposite ? ' opposite' : '')}
                  disabled={!baseline && opposite}
                  aria-pressed={selected}
                  title={issue ?? row.name}
                  onClick={() => {
                    if (baseline) void (opposite ? history.swap() : history.selectA(row.id));
                    else void history.selectB(row.id);
                    close();
                  }}
                >
                  <span className="rec-check">{selected && <Glyph name="check" />}</span>
                  <span className="rec-copy">
                    <span className="rec-name">
                      <b>{row.name}</b>
                      {(opposite || row === rows[0]) && (
                        <span className="rec-tag">
                          {opposite ? (baseline ? 'Run B' : 'Baseline A') : 'Latest'}
                        </span>
                      )}
                    </span>
                    <small>
                      #{row.id} · {when.format(row.time)} · {format(row.count)} × {row.limit / 1e6}s
                      {row.victory ? ' · Victory' : ''}
                    </small>
                    {issue && <small>{issue}</small>}
                  </span>
                  <Faces team={row.team} />
                  <span className="rec-score">{format(row.dps)}</span>
                  {!baseline && a && (
                    <span className={'rec-change ' + (issue ? 'muted' : tone(row.dps - a.dps))}>
                      {issue || opposite ? '—' : percent(a.dps, row.dps)}
                    </span>
                  )}
                </button>
              );
            })}
            {found.length > limit && (
              <button className="rec-more" onClick={() => more(limit + 40)}>
                Show more
              </button>
            )}
            {!found.length && <p>No matching runs</p>}
          </div>
          <div className="rec-foot">
            {baseline ? (
              'Select a run to pin as A'
            ) : (
              <button aria-pressed={compatible} onClick={() => filter(!compatible)}>
                <Glyph name="filter" />
                {compatible ? 'Matching conditions and seeds' : 'All runs'}
              </button>
            )}
            <span>
              {found.length} of {rows.length}
            </span>
          </div>
        </div>
      )}
    </div>
  );
}
