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
import { english } from '../../domain/localization';
import { palette } from '../../components/ui/format';
import type { ReplayEvent } from '../../domain/replay/events';
import type { Playback } from './usePlayback';
import { Panel } from '../../components/ui/Panel';
import { EventTooltip } from './EventTooltip';
import {
  eventLogRows,
  logCategories,
  logCategory,
  logRowAt,
  logTypeLabel,
  LOG_EVENT_STRIDE,
} from './eventLogRows';

const OVERSCAN_PX = 600;

export function EventLog({ playback: p }: { playback: Playback }) {
  const [query, setQuery] = useState(''),
    [type, setType] = useState('all'),
    [actor, setActor] = useState('all'),
    { model: m, state: s } = p;
  const [tooltip, setTooltip] = useState<{ event: ReplayEvent; anchor: HTMLElement } | null>(null);
  const [scrollTop, setScrollTop] = useState(0);
  const [viewportHeight, setViewportHeight] = useState(620);
  const containerRef = useRef<HTMLDivElement>(null);
  const tooltipId = useId();
  const hideTooltip = useCallback(() => setTooltip(null), []);

  const actors = useMemo(
    () =>
      m.request.actors.map(({ slot, character_id }) => ({
        slot,
        label: english.character(character_id),
      })),
    [m.request.actors],
  );
  const types = useMemo(() => {
    const categories = new Map<string, keyof typeof logCategories>();
    for (const e of m.events) {
      if (!categories.has(e.kind)) categories.set(e.kind, logCategory(e));
    }
    return categories;
  }, [m.events]);
  const typeGroups = useMemo(
    () =>
      Object.entries(logCategories).map(([category, label]) => ({
        category,
        label,
        kinds: [...types.keys()]
          .filter((kind) => types.get(kind) === category)
          .sort((a, b) => logTypeLabel(a).localeCompare(logTypeLabel(b))),
      })),
    [types],
  );
  const { rows, height } = useMemo(() => {
    const search = query.trim().toLowerCase();
    const searchedActor = search && actors.find(({ label }) => label.toLowerCase() === search);
    const filtered = m.events.filter((e) => {
      if (actor !== 'all' && String(e.owner) !== actor) return false;
      if (type !== 'all' && type !== `kind:${e.kind}` && type !== `group:${types.get(e.kind)}`)
        return false;
      if (!search) return true;
      if (searchedActor) return e.owner === searchedActor.slot;
      return [
        e.actor,
        e.action,
        logTypeLabel(e.kind),
        e.kind,
        (e.hit && m.report.metadata_catalog?.[e.hit.metadata_id]?.packet.damage_effect_id) ??
          e.trace?.data?.damage_effect_id,
        e.trace?.data?.ability_id,
        e.trace?.data?.buff_id,
        e.trace?.data?.utility_id,
      ]
        .join(' ')
        .toLowerCase()
        .includes(search);
    });
    return eventLogRows(
      filtered,
      actors.map(({ slot }) => slot),
    );
  }, [m.events, m.report.metadata_catalog, types, actors, query, actor, type]);

  useLayoutEffect(() => {
    const el = containerRef.current;
    if (!el) return;
    const updateHeight = () => {
      if (el.clientHeight > 0) {
        setViewportHeight(el.clientHeight);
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

  const start = logRowAt(rows, Math.max(0, scrollTop - OVERSCAN_PX));
  const end = logRowAt(rows, scrollTop + viewportHeight + OVERSCAN_PX);
  const visibleRows = rows.slice(start, end + 1);
  const topSpacer = visibleRows[0]?.offset ?? 0;
  const bottomSpacer = height - (visibleRows.at(-1)?.end ?? height);

  return (
    <Panel title="Combat event log">
      <span className="chart-note">Click an event to seek · hover or focus for details</span>
      <div className="trace-controls">
        <input
          id="trace-search"
          type="search"
          aria-label="Search combat events"
          placeholder="Search events…"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
        />
        <select
          id="trace-actor"
          aria-label="Filter by actor"
          value={actor}
          onChange={(e) => setActor(e.target.value)}
        >
          <option value="all">All actors</option>
          {actors.map(({ slot, label }) => (
            <option key={slot} value={slot}>
              {label}
            </option>
          ))}
          <option value="null">Team / system</option>
        </select>
        <select
          id="trace-kind"
          aria-label="Filter by event type"
          value={type}
          onChange={(e) => setType(e.target.value)}
        >
          <option value="all">All events</option>
          {typeGroups
            .filter(({ kinds }) => kinds.length > 0)
            .map(({ category, label, kinds }) => (
              <optgroup key={category} label={label}>
                <option value={`group:${category}`}>All {label.toLowerCase()}</option>
                {kinds.map((kind) => (
                  <option key={kind} value={`kind:${kind}`}>
                    {logTypeLabel(kind)}
                  </option>
                ))}
              </optgroup>
            ))}
        </select>
      </div>
      <div id="combat-timeline" ref={containerRef} onScroll={handleScroll}>
        <div
          className="sample-log"
          style={
            {
              '--columns': actors.length + 1,
              '--log-event-stride': `${LOG_EVENT_STRIDE}px`,
            } as CSSProperties
          }
        >
          <div className="sample-log-header">
            <span>{p.timeLabel} (s)</span>
            {actors.map(({ slot, label }, i) => (
              <strong key={slot} style={{ '--actor': palette[i % 4] } as CSSProperties}>
                {label}
              </strong>
            ))}
            <strong>Team / system</strong>
          </div>
          {rows.length ? (
            <>
              {topSpacer > 0 && <div style={{ height: topSpacer }} aria-hidden="true" />}
              {visibleRows.map(({ time, cells, offset, end }) => (
                <div className="sample-log-row" key={time} style={{ height: end - offset }}>
                  <time>{(p.displayTime(time) / 1e6).toFixed(3)}</time>
                  {cells.map((entries, column) => (
                    <div key={actors[column]?.slot ?? 'global'}>
                      {entries.map((e) => (
                        <button
                          className={`log-event ${e.hit ? 'log-hit' : ''} ${e.index < s.count ? 'event-past' : ''} ${e.index === s.last?.index ? 'event-current' : ''}`}
                          data-log-event={e.index}
                          key={e.index}
                          aria-describedby={tooltip?.event === e ? tooltipId : undefined}
                          onPointerEnter={(event) =>
                            setTooltip({ event: e, anchor: event.currentTarget })
                          }
                          onPointerLeave={hideTooltip}
                          onFocus={(event) => setTooltip({ event: e, anchor: event.currentTarget })}
                          onBlur={hideTooltip}
                          onClick={() => p.seek(e.time, e.index + 1)}
                        >
                          <span>{e.action}</span>
                          <small>
                            <span>{logTypeLabel(e.kind)}</span>
                            {e.hit && (
                              <b>
                                {e.hit.critical ? 'CRIT · ' : ''}
                                {BigInt(e.hit.rounded_damage).toLocaleString()}
                              </b>
                            )}
                          </small>
                        </button>
                      ))}
                    </div>
                  ))}
                </div>
              ))}
              {bottomSpacer > 0 && <div style={{ height: bottomSpacer }} aria-hidden="true" />}
            </>
          ) : (
            <p className="unavailable">No matching events.</p>
          )}
        </div>
      </div>
      {tooltip && (
        <EventTooltip
          id={tooltipId}
          anchor={tooltip.anchor}
          timestamp={`${p.timeLabel} ${(p.displayTime(tooltip.event.time) / 1e6).toFixed(3)}s`}
          detail={tooltip.event.detail}
          onClose={hideTooltip}
        />
      )}
    </Panel>
  );
}
