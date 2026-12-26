import { display } from '../../domain/localization';
import { msg, tr } from '../../domain/locale';
import type { ScenarioReport } from '../../domain/contracts/report';
import type { ReplayEvent } from '../../domain/replay/events';
import { sourceLabel } from '../../domain/reports/source-label';

export const LOG_EVENT_STRIDE = 48;
// Four pixels on each side of the event stack and the row separator.
const ROW_PADDING = 9;

export const logCategories = {
  actions: msg('Actions and switches'),
  impact: msg('Damage, healing and Break'),
  resources: msg('Energy and resources'),
  effects: msg('Effects and reactions'),
  system: msg('State and system'),
};

const typeLabels: Record<string, string> = {
  rotation_warning: msg('Rotation warning'),
  invoke_ability: msg('Ability used'),
  switch_actor: msg('Actor switched'),
  switch_actor_noop: msg('Actor already active'),
  hit_damage: msg('Hit calculation'),
  damage_receipt: msg('Damage dealt'),
  state_boundary: msg('Recorded state'),
};

export function logTypeLabel(kind: string) {
  if (!typeLabels[kind] && display.locale !== 'en') {
    if (display.hasMessage(kind)) return display.text(kind);
    if (kind.endsWith('_energy_grant')) return tr('Energy gained');
  }
  const label = kind.replaceAll('_', ' ');
  return tr(typeLabels[kind] ?? label.charAt(0).toUpperCase() + label.slice(1));
}

// Break transitions belong together in the log. Keep the original owner for
// playback, source navigation and searches by the character who broke the target.
function isBreakTransition(e: ReplayEvent) {
  return e.kind === 'target_broken' || e.kind === 'target_break_recovered';
}

export function logSlot(e: ReplayEvent) {
  return isBreakTransition(e) ? null : e.owner;
}

export function breakSummary(e: ReplayEvent) {
  if (!isBreakTransition(e)) return;
  const index = e.trace?.data?.target_index;
  const target = index === undefined ? tr('Target') : tr('Target') + ' ' + (index + 1);
  if (e.kind === 'target_break_recovered') return target + ' ' + tr('· Gauge restored');
  return e.owner === null ? target : target + ' ' + tr('· Broken by') + ' ' + e.actor;
}

export function logCaption(e: ReplayEvent, includeActor: boolean) {
  const summary = breakSummary(e);
  const type = logTypeLabel(e.kind);
  const title = includeActor && !summary ? e.actor + ' · ' + e.action : e.action;
  return { title, subtitle: summary ?? (type === e.action ? '' : type) };
}

export function eventHeading(e: ReplayEvent, report: ScenarioReport) {
  if (isBreakTransition(e)) return e.action;
  const meta = e.hit && report.metadata_catalog![e.hit.metadata_id];
  const title = meta
    ? sourceLabel({ ability_id: meta.action.ability_id, effect_id: meta.packet.damage_effect_id })
    : e.action;
  return e.actor + ' · ' + title;
}

export function logSearchText(e: ReplayEvent, report: ScenarioReport) {
  return [
    eventHeading(e, report),
    e.actor,
    e.action,
    breakSummary(e),
    logTypeLabel(e.kind),
    e.blockedCommand !== undefined ? e.detail : undefined,
    e.kind,
    (e.hit && report.metadata_catalog?.[e.hit.metadata_id]?.packet.damage_effect_id) ??
      e.trace?.data?.damage_effect_id,
    e.trace?.data?.ability_id,
    e.trace?.data?.buff_id,
    e.trace?.data?.utility_id,
  ]
    .join(' ')
    .toLowerCase();
}

export function logCategory(event: ReplayEvent): keyof typeof logCategories {
  const { kind } = event;
  if (
    event.blockedCommand !== undefined ||
    event.actionCommand !== undefined ||
    /^(switch_actor|support_dispatch)/.test(kind)
  )
    return 'actions';
  // A hit index links an event to its cause. Grants and effects can have one too.
  if (event.grant || event.fanout) return 'resources';
  if (
    event.hit ||
    /^(damage_|hit_damage|break_|target_break|target_broken|actor_damage|reaction_damage)/.test(
      kind,
    ) ||
    /(^|_)heal(ing)?(_|$)/.test(kind)
  )
    return 'impact';
  if (event.trace?.data?.buff_id || event.trace?.data?.shield_id) return 'effects';
  if (
    event.trace?.data?.resource_deposits ||
    /energy|cycle|stamina|charge|_(gain|spend|refill|granted|refund)$/.test(kind) ||
    kind.startsWith('chiz_market_') ||
    kind === 'chiz_press_settlement' ||
    kind === 'chiz_surplus_interest' ||
    kind === 'shinku_fading_reason_grant' ||
    kind === 'adler_a1_karma_grant'
  )
    return 'resources';
  if (event.owner !== null || /buff|shield|status|reaction|timer/.test(kind)) return 'effects';
  return 'system';
}

export function eventLogRows(events: ReplayEvent[], slots: (number | null)[]) {
  const columns = new Map(slots.map((slot, index) => [slot, index]));
  const groups = new Map<number, ReplayEvent[][]>();
  for (const event of events) {
    let cells = groups.get(event.time);
    if (!cells) {
      cells = Array.from({ length: slots.length }, () => []);
      groups.set(event.time, cells);
    }
    // Narrow layouts collapse all actors into a single event column.
    const column = slots.length === 1 ? 0 : columns.get(logSlot(event))!;
    cells[column].push(event);
  }
  const offsets = new Map<ReplayEvent, number>();
  let height = 0;
  const rows = [...groups].map(([time, cells]) => {
    const offset = height;
    for (const cell of cells) {
      cell.forEach((event, index) => offsets.set(event, offset + index * LOG_EVENT_STRIDE));
    }
    height += Math.max(...cells.map((cell) => cell.length)) * LOG_EVENT_STRIDE + ROW_PADDING;
    return { time, cells, offset, end: height };
  });
  return { rows, height, offsets };
}

export function logRowAt(rows: ReturnType<typeof eventLogRows>['rows'], offset: number) {
  let start = 0;
  let end = rows.length;
  while (start < end) {
    const middle = (start + end) >>> 1;
    if (rows[middle].end <= offset) start = middle + 1;
    else end = middle;
  }
  return start;
}

// Filters leave gaps in the original event indices. The cursor is an exclusive
// upper bound, including when several entries share one timestamp.
export function currentLogEvent(filtered: ReplayEvent[], count: number): ReplayEvent | undefined {
  let start = 0;
  let end = filtered.length;
  while (start < end) {
    const mid = (start + end) >>> 1;
    if (filtered[mid].index < count) start = mid + 1;
    else end = mid;
  }
  return filtered[start - 1];
}
