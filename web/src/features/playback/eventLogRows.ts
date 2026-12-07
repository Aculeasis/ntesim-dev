import type { ReplayEvent } from '../../domain/replay/events';

export const LOG_EVENT_STRIDE = 48;
// Four pixels on each side of the event stack and the row separator.
const ROW_PADDING = 9;

export const logCategories = {
  actions: 'Actions and switches',
  impact: 'Damage, healing and Break',
  resources: 'Energy and resources',
  effects: 'Effects and reactions',
  system: 'State and system',
};

const typeLabels: Record<string, string> = {
  invoke_ability: 'Ability used',
  switch_actor: 'Actor switched',
  switch_actor_noop: 'Actor already active',
  hit_damage: 'Hit calculation',
  damage_receipt: 'Damage dealt',
  state_boundary: 'Recorded state',
};

export function logTypeLabel(kind: string) {
  const label = kind.replaceAll('_', ' ');
  return typeLabels[kind] ?? label.charAt(0).toUpperCase() + label.slice(1);
}

export function logCategory(event: ReplayEvent): keyof typeof logCategories {
  const { kind } = event;
  if (event.admitted || /^(switch_actor|support_dispatch)/.test(kind)) return 'actions';
  if (
    event.hit ||
    event.trace?.hit_index !== undefined ||
    /^(damage_|hit_|healing_|heal_|break_|target_break|target_broken)/.test(kind) ||
    kind.endsWith('_heal')
  )
    return 'impact';
  if (event.grant || event.fanout || /energy|cycle|stamina|charge/.test(kind)) return 'resources';
  if (event.owner !== null || /buff|shield|status|reaction|timer/.test(kind)) return 'effects';
  return 'system';
}

export function eventLogRows(events: ReplayEvent[], slots: number[]) {
  const columns = new Map(slots.map((slot, index) => [slot, index]));
  const groups = new Map<number, ReplayEvent[][]>();
  for (const event of events) {
    let cells = groups.get(event.time);
    if (!cells) {
      cells = Array.from({ length: slots.length + 1 }, () => []);
      groups.set(event.time, cells);
    }
    const column = event.owner === null ? slots.length : (columns.get(event.owner) ?? slots.length);
    cells[column].push(event);
  }
  let height = 0;
  const rows = [...groups].map(([time, cells]) => {
    const offset = height;
    height += Math.max(...cells.map((cell) => cell.length)) * LOG_EVENT_STRIDE + ROW_PADDING;
    return { time, cells, offset, end: height };
  });
  return { rows, height };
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
