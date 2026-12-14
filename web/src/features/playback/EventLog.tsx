import { fixed, tr, locale } from '../../domain/locale';
import {
  useCallback,
  useId,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
  type CSSProperties,
  type UIEvent,
} from 'react';
import { display } from '../../domain/localization';
import { palette } from '../../components/ui/format';
import type { ReplayEvent } from '../../domain/replay/events';
import type { Playback } from './usePlayback';
import { ReplayPanel } from './ReplayPanel';
import { Panel } from '../../components/ui/Panel';
import { EventTooltip } from './EventTooltip';
import { EventDetails } from './EventDetails';
import type { SourceExecution } from '../../domain/contracts/source';
import {
  currentLogEvent,
  eventLogRows,
  logCaption,
  logCategories,
  logCategory,
  logRowAt,
  logSearchText,
  logSlot,
  logTypeLabel,
  LOG_EVENT_STRIDE,
} from './eventLogRows';

const OVERSCAN_PX = 600;

function visibleEvent(e: ReplayEvent) {
  return (
    e.kind !== 'state_boundary' && !(e.kind === 'hit_damage' && e.trace?.hit_index !== undefined)
  );
}

function EventLabel({ event, narrow }: { event: ReplayEvent; narrow: boolean }) {
  const { title, subtitle } = logCaption(event, narrow);
  return (
    <>
      <span>{title}</span>
      {(subtitle || event.hit) && (
        <small>
          <span>{subtitle}</span>
          {event.hit && (
            <b>
              {event.hit.critical ? tr('CRIT ·') + ' ' : ''}
              {BigInt(event.hit.rounded_damage).toLocaleString(locale)}
            </b>
          )}
        </small>
      )}
    </>
  );
}

type LogProps = { playback: Playback; execution: SourceExecution };

export function EventLog(props: LogProps) {
  const [filters, setFilters] = useState({ query: '', type: 'all', actor: 'all' });
  return (
    <ReplayPanel id="log">
      <LogContents {...props} filters={filters} setFilters={setFilters} />
    </ReplayPanel>
  );
}

type Filters = { query: string; type: string; actor: string };

function LogContents({
  playback: p,
  execution,
  filters,
  setFilters,
}: LogProps & { filters: Filters; setFilters: (next: Filters) => void }) {
  const { query, type, actor } = filters;
  const { model: m, state: s } = p;
  const [tooltip, setTooltip] = useState<{ event: ReplayEvent; anchor: HTMLElement } | null>(null);
  const [narrow, setNarrow] = useState(false);
  const [scrollTop, setScrollTop] = useState(0);
  const [viewportHeight, setViewportHeight] = useState(620);
  const containerRef = useRef<HTMLDivElement>(null);
  const tooltipId = useId();
  const hideTooltip = useCallback(() => setTooltip(null), []);

  const actors = useMemo(
    () =>
      m.request.actors.map(({ slot, character_id }, i) => ({
        slot,
        label: display.character(character_id),
        color: palette[i % 4],
      })),
    [m.request.actors, locale],
  );
  const types = useMemo(() => {
    const categories = new Map<string, keyof typeof logCategories>();
    for (const e of m.events) {
      if (visibleEvent(e) && !categories.has(e.kind)) categories.set(e.kind, logCategory(e));
    }
    return categories;
  }, [m.events]);
  const typeGroups = useMemo(
    () =>
      Object.entries(logCategories).map(([category, label]) => ({
        category,
        label: tr(label),
        kinds: [...types.keys()]
          .filter((kind) => types.get(kind) === category)
          .sort((a, b) => logTypeLabel(a).localeCompare(logTypeLabel(b))),
      })),
    [types],
  );
  const searching = Boolean(query.trim());
  const searchText = useMemo(
    () =>
      searching ? m.events.map((e) => (visibleEvent(e) ? logSearchText(e, m.report) : '')) : [],
    [m, searching],
  );
  const { rows, height, offsets, columns, filtered } = useMemo(() => {
    const search = query.trim().toLowerCase();
    const searchedActor = search && actors.find(({ label }) => label.toLowerCase() === search);
    const filtered = m.events.filter((e) => {
      if (!visibleEvent(e)) return false;
      if (actor !== 'all' && String(logSlot(e)) !== actor) return false;
      if (type !== 'all' && type !== `kind:${e.kind}` && type !== `group:${types.get(e.kind)}`)
        return false;
      if (!search) return true;
      if (searchedActor) return e.owner === searchedActor.slot;
      return searchText[e.index].includes(search);
    });
    let columns = [...actors, { slot: null, label: tr('Team / system'), color: undefined }];
    if (actor !== 'all' || type !== 'all' || search) {
      const visible = new Set(filtered.map(logSlot));
      columns = columns.filter(({ slot }) => visible.has(slot));
    }
    if (!columns.length || (narrow && columns.length > 1)) {
      columns = [{ slot: null, label: tr('Event'), color: undefined }];
    }
    return {
      columns,
      filtered,
      ...eventLogRows(
        filtered,
        columns.map(({ slot }) => slot),
      ),
    };
  }, [m.events, searchText, types, actors, query, actor, type, narrow]);

  useLayoutEffect(() => {
    const el = containerRef.current;
    if (!el) return;
    const updateHeight = () => {
      if (el.clientHeight > 0) {
        setViewportHeight(el.clientHeight);
        setNarrow(el.clientWidth < 690);
      }
    };
    updateHeight();
    if (typeof ResizeObserver !== 'undefined') {
      const observer = new ResizeObserver(updateHeight);
      observer.observe(el);
      return () => observer.disconnect();
    }
  }, []);

  useLayoutEffect(() => {
    if (containerRef.current) {
      containerRef.current.scrollTop = 0;
    }
    setScrollTop(0);
    hideTooltip();
  }, [query, actor, type, m, hideTooltip]);

  const handleScroll = useCallback(
    (e: UIEvent<HTMLDivElement>) => {
      setScrollTop(e.currentTarget.scrollTop);
      hideTooltip();
    },
    [hideTooltip],
  );

  const current = currentLogEvent(filtered, s.count);
  useLayoutEffect(() => {
    const list = containerRef.current;
    if (!list) return;
    const top = current ? offsets.get(current)! : 0;
    const height =
      list.clientHeight - (list.querySelector('.sample-log-header')?.clientHeight ?? 0);
    if (top < list.scrollTop || top + LOG_EVENT_STRIDE > list.scrollTop + height) {
      list.scrollTop = Math.max(0, top - height / 3);
      setScrollTop(list.scrollTop);
    }
  }, [current, offsets, viewportHeight]);
  const start = logRowAt(rows, Math.max(0, scrollTop - OVERSCAN_PX));
  const end = logRowAt(rows, scrollTop + viewportHeight + OVERSCAN_PX);
  const visibleRows = rows.slice(start, end + 1);
  const topSpacer = visibleRows[0]?.offset ?? 0;
  const bottomSpacer = height - (visibleRows.at(-1)?.end ?? height);
  const caption = tooltip && logCaption(tooltip.event, true);

  return (
    <Panel title={tr('Combat event log')}>
      <div className="trace-controls">
        <input
          id="trace-search"
          type="search"
          aria-label={tr('Search combat events')}
          placeholder={tr('Search events…')}
          value={query}
          onChange={(e) => setFilters({ ...filters, query: e.target.value })}
        />
        <select
          id="trace-actor"
          aria-label={tr('Filter by actor')}
          value={actor}
          onChange={(e) => setFilters({ ...filters, actor: e.target.value })}
        >
          <option value="all">{tr('All actors')}</option>
          {actors.map(({ slot, label }) => (
            <option key={slot} value={slot}>
              {label}
            </option>
          ))}
          <option value="null">{tr('Team / system')}</option>
        </select>
        <select
          id="trace-kind"
          aria-label={tr('Filter by event type')}
          value={type}
          onChange={(e) => setFilters({ ...filters, type: e.target.value })}
        >
          <option value="all">{tr('All events')}</option>
          {typeGroups
            .filter(({ kinds }) => kinds.length > 0)
            .map(({ category, label, kinds }) => (
              <optgroup key={category} label={label}>
                <option value={`group:${category}`}>{tr('All {0}', label.toLowerCase())}</option>
                {kinds.map((kind) => (
                  <option key={kind} value={`kind:${kind}`}>
                    {logTypeLabel(kind)}
                  </option>
                ))}
              </optgroup>
            ))}
        </select>
      </div>
      {current ? (
        <EventDetails
          key={current.index}
          execution={execution}
          event={current}
          onViewScript={p.playing ? p.toggle : undefined}
          timestamp={p.timeLabel + ' ' + fixed(p.displayTime(current.time) / 1e6, 3) + tr('s')}
        />
      ) : (
        <aside className="replay-inspector event-inspector">
          {tr('Select an event to inspect it.')}
        </aside>
      )}
      <div id="combat-timeline" ref={containerRef} onScroll={handleScroll}>
        <div
          className={narrow ? 'sample-log narrow-log' : 'sample-log'}
          style={
            {
              '--columns': columns.length,
              '--log-event-stride': `${LOG_EVENT_STRIDE}px`,
            } as CSSProperties
          }
        >
          <div className="sample-log-header">
            <span>
              {p.timeLabel}
              {' ' + tr('(s)')}
            </span>
            {columns.map(({ slot, label, color }) => (
              <strong key={slot ?? 'global'} style={{ '--actor': color } as CSSProperties}>
                {label}
              </strong>
            ))}
          </div>
          {rows.length ? (
            <>
              {topSpacer > 0 && <div style={{ height: topSpacer }} aria-hidden="true" />}
              {visibleRows.map(({ time, cells, offset, end }) => (
                <div className="sample-log-row" key={time} style={{ height: end - offset }}>
                  <time>{fixed(p.displayTime(time) / 1e6, 3)}</time>
                  {cells.map((entries, column) => (
                    <div key={columns[column].slot ?? 'global'}>
                      {entries.map((e) => (
                        <button
                          className={`log-event ${e.hit ? 'log-hit' : ''} ${e.index < s.count ? 'event-past' : ''} ${e.index === current?.index ? 'event-current' : ''}`}
                          data-log-event={e.index}
                          key={e.index}
                          aria-describedby={tooltip?.event === e ? tooltipId : undefined}
                          onPointerEnter={(event) =>
                            setTooltip({ event: e, anchor: event.currentTarget })
                          }
                          onPointerLeave={hideTooltip}
                          onFocus={(event) => setTooltip({ event: e, anchor: event.currentTarget })}
                          onBlur={hideTooltip}
                          aria-pressed={e.index === current?.index}
                          onClick={() => {
                            hideTooltip();
                            p.seek(e.time, e.index + 1);
                          }}
                        >
                          <EventLabel event={e} narrow={narrow} />
                        </button>
                      ))}
                    </div>
                  ))}
                </div>
              ))}
              {bottomSpacer > 0 && <div style={{ height: bottomSpacer }} aria-hidden="true" />}
            </>
          ) : (
            <p className="unavailable">{tr('No matching events.')}</p>
          )}
        </div>
      </div>
      {tooltip && caption && (
        <EventTooltip
          id={tooltipId}
          anchor={tooltip.anchor}
          timestamp={`${p.timeLabel} ${fixed(p.displayTime(tooltip.event.time) / 1e6, 3)}${tr('s')}`}
          detail={[caption.title, caption.subtitle].filter(Boolean).join(' · ')}
          onClose={hideTooltip}
        />
      )}
    </Panel>
  );
}
