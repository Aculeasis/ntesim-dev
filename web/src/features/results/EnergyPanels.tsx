import { tr } from '../../domain/locale';
import { ACTION_LABELS, type ActionCategoryKey } from '../../domain/contracts/action-role';
import type { TimeBasis } from '../../domain/contracts/clocks';
import { useState } from 'react';
import type { TrialResult } from '../../domain/contracts/trials';
import { display } from '../../domain/localization';
import { palette, format } from '../../components/ui/format';
import { Panel, Select } from '../../components/ui/Panel';
import { BarChart } from '../../components/charts/BarChart';
import { PieChart } from '../../components/charts/PieChart';
import { StackedBars } from '../../components/charts/StackedBars';
import { energySourceDetails } from '../../domain/reports/energy-sources';

const colors: Record<ActionCategoryKey, string> = {
  attack: '#ca7ead',
  skill: '#ed8c3a',
  burst: '#e3d64a',
  qte: '#a992e8',
  arc: '#59abd8',
  special: '#38ba9f',
  dash: '#e58782',
  jump: '#a5b5c7',
  invoke: '#a4cc42',
};
const actionCategories = (Object.keys(ACTION_LABELS) as ActionCategoryKey[]).map((key) => ({
  key,
  name: ACTION_LABELS[key],
  color: colors[key],
}));

export function EnergyPanels({
  result,
  timeBasis = 'relative',
  onTimeBasisChange,
}: {
  result: TrialResult;
  timeBasis?: TimeBasis;
  onTimeBasisChange?: (basis: TimeBasis) => void;
}) {
  const { request, aggregate: a } = result,
    [field, setField] = useState('energy');
  const [actionView, setActionView] = useState('counts');
  const energyField = field as 'energy' | 'effective' | 'overflow';
  const total = (key: 'energy' | 'effective' | 'overflow') =>
    a.energy_sources.reduce((n, s) => n + s[key].mean, 0);
  const damageShare = actionView === 'damage';
  const actionValue = (actor: (typeof a.actors)[number], key: ActionCategoryKey) =>
    (damageShare ? actor.action_damage[key] : actor.actions[key]?.mean) ?? 0;
  const actionSeries = actionCategories
    .map((c) => ({ ...c, name: tr(c.name) }))
    .filter(({ key }) => a.actors.some((actor) => actionValue(actor, key) > 0));
  const reactionColors: Record<string, string> = {
    Blossom: '#62d8b1',
    Hexed: '#f45e88',
    Scorch: '#ed8c3a',
    Nova: '#a992e8',
    Stain: '#64c4e5',
    Remora: '#ecdb68',
    Charge: '#eadb37',
    Discord: '#ca7ead',
  };
  const sources = new Map<string, { name: string; values: number[] }>();
  for (const source of a.energy_sources) {
    const details = energySourceDetails(source.source, source.kind);
    const key = JSON.stringify([source.source, details.label]);
    const row = sources.get(key) ?? {
      name: tr(details.label),
      values: a.actors.map(() => 0),
    };
    const recipient = a.actors.findIndex((actor) => actor.slot === source.actor_index);
    if (recipient >= 0) row.values[recipient] += source[energyField].mean;
    sources.set(key, row);
  }
  const hasReactions = Boolean(a.reactions && a.reactions.length > 0);
  return (
    <>
      <div className={`${hasReactions ? 'three-column' : 'two-column'} energy-overview`}>
        <Panel
          title={tr('Actions')}
          className="actions-panel"
          controls={
            <select
              id="actions-view"
              aria-label={tr('Actions view')}
              value={actionView}
              onChange={(event) => setActionView(event.target.value)}
            >
              <option value="counts">{tr('Counts')}</option>
              <option value="damage">{tr('Damage share')}</option>
            </select>
          }
        >
          <div id="action-chart">
            <StackedBars
              rows={a.actors.map((x) => ({
                name: display.character(x.character_id),
                values: actionSeries.map(({ key }) => actionValue(x, key)),
              }))}
              series={actionSeries}
              unit={damageShare ? 'damage' : 'admitted actions'}
              share={damageShare}
            />
          </div>
        </Panel>
        <Panel
          title={tr('Field Time Distribution')}
          controls={
            <button
              type="button"
              className="time-basis-toggle"
              aria-label={tr('Field time distribution time basis')}
              onClick={() =>
                onTimeBasisChange?.(timeBasis === 'relative' ? 'absolute' : 'relative')
              }
            >
              {timeBasis === 'relative' ? tr('relative') : tr('absolute')}
            </button>
          }
        >
          <div id="field-time">
            <PieChart
              rows={a.actors.map((x) => ({
                name: display.character(x.character_id),
                value: x.field[timeBasis]?.mean ?? 0,
                color: palette[x.slot % palette.length],
              }))}
              label={tr('seconds')}
            />
          </div>
        </Panel>
        {hasReactions && (
          <Panel title={tr('Esper Cycles')}>
            <div id="esper-cycles">
              <BarChart
                rows={a.reactions.map((r, i) => ({
                  name: tr(r.name),
                  value: r.mean,
                  min: r.min,
                  max: r.max,
                  std: r.std,
                  color: reactionColors[r.name] || palette[i % palette.length],
                }))}
                unit={tr('reactions')}
              />
            </div>
          </Panel>
        )}
      </div>
      <div className="energy-details">
        <Panel
          title={tr('Energy Per Source')}
          controls={
            <Select
              id="energy-type"
              label={tr('Accounting')}
              value={field}
              onChange={setField}
              options={[
                ['energy', tr('Gross granted')],
                ['effective', tr('Retained')],
                ['overflow', tr('Overflow')],
              ]}
            />
          }
        >
          <div id="energy-sources">
            <div className="energy-accounting">
              <span>
                {tr('Gross') + ' '}
                {format(total('energy'), 2)}
              </span>
              <span>
                {tr('Retained') + ' '}
                {format(total('effective'), 2)}
              </span>
              <span>
                {tr('Overflow') + ' '}
                {format(total('overflow'), 2)}
              </span>
            </div>
            <StackedBars
              rows={[...sources.values()].sort(
                (x, y) => y.values.reduce((n, v) => n + v, 0) - x.values.reduce((n, v) => n + v, 0),
              )}
              series={a.actors.map((x) => ({
                name: display.character(x.character_id),
                color: palette[x.slot % palette.length],
              }))}
              unit={tr('energy')}
            />
          </div>
        </Panel>
        <Panel title={tr('Character Energy at End of Simulation')}>
          <div id="ending-energy">
            <BarChart
              rows={a.actors.map((x) => ({
                name: display.character(x.character_id),
                value: x.energy.mean,
                min: x.energy.min,
                max: x.energy.max,
                std: x.energy.std,
                color: palette[x.slot % palette.length],
              }))}
              unit={tr('energy')}
              max={Math.max(...request.actors.map((x) => x.energy_capacity))}
            />
          </div>
        </Panel>
      </div>
    </>
  );
}
