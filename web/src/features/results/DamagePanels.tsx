import { tr } from '../../domain/locale';
import type { TimeBasis } from '../../domain/contracts/clocks';
import type { ActorAggregate } from '../../domain/contracts/trials';
import type { DamageInterval } from '../../domain/replay/events';
import { useState } from 'react';
import { display } from '../../domain/localization';
import { CATALOG } from '../../domain/catalog';
import { palette, elementColors } from '../../components/ui/format';
import { Panel, Select } from '../../components/ui/Panel';
import { TimeChart } from '../../components/charts/TimeChart';
import { PieChart } from '../../components/charts/PieChart';
import { BarChart } from '../../components/charts/BarChart';
import { SourceDamagePanel, type SourceDamageProps } from './SourceDamagePanel';

export function elementDpsRows(actors: ActorAggregate[], basis: TimeBasis) {
  const elements = new Map<string, number>();
  let mental = 0;
  for (const actor of actors) {
    const total = actor.dps[basis];
    const part = actor.mental_dps[basis];
    if (!total || !part) continue;
    mental += part.mean;
    const remaining = total.mean - part.mean;
    if (remaining <= 0) continue;
    const name = CATALOG.characters.find((c) => c.id === actor.character_id)?.element || 'Unknown';
    elements.set(name, (elements.get(name) ?? 0) + remaining);
  }
  if (mental > 0) elements.set('Mental', mental);
  return Array.from(elements, ([name, value]) => ({
    name: tr(name),
    value,
    color: elementColors[name],
  }));
}

export function DamagePanels({
  onInspect,
  result,
  timeBasis = 'relative',
  ...sourceControls
}: SourceDamageProps & {
  onInspect?: (interval: DamageInterval) => void;
}) {
  const { aggregate: a } = result,
    lastTime = a.timeline[a.timeline.length - 1]?.time,
    horizon = lastTime ?? 0;
  const [timeline, setTimeline] = useState('dps'),
    [kind, setKind] = useState('dps'),
    [distribution, setDistribution] = useState('character');
  const aggregateDps = a.metrics.dps?.[timeBasis] ?? null;
  const fieldActors = a.actors.filter((x) => x.field[timeBasis].mean > 0);
  const noFieldActors = a.actors.filter((x) => x.field[timeBasis].mean === 0);
  const field = kind === 'hits' ? 'hits' : kind === 'dps' ? 'dps' : 'damage';
  const units: [string, string][] = [
    ['dps', 'DPS'],
    ['damage', tr('Damage')],
    ['hits', tr('Damage instances')],
  ];
  return (
    <>
      <div className="report-timelines">
        <Panel
          title={tr('Damage Timeline (absolute time)')}
          controls={
            <Select
              id="timeline-type"
              label={tr('Type')}
              value={timeline}
              onChange={setTimeline}
              options={[
                ['dps', tr('Damage per second')],
                ['cumulative', tr('Cumulative Damage')],
              ]}
            />
          }
        >
          <div id="damage-timeline">
            <TimeChart
              points={a.timeline}
              onInspect={
                onInspect
                  ? (i) =>
                      onInspect({
                        start: Math.round((a.timeline[i - 1]?.time ?? 0) * 1e6),
                        end: Math.round(a.timeline[i].time * 1e6),
                        last: i === a.timeline.length - 1,
                      })
                  : undefined
              }
              horizon={horizon}
              cumulative={timeline === 'cumulative'}
              statKey={timeline === 'cumulative' ? 'cumulative' : 'dps'}
              label={timeline === 'cumulative' ? tr('Cumulative damage') : tr('Damage per second')}
            />
          </div>
        </Panel>
      </div>
      {aggregateDps ? (
        <div className="three-column damage-distributions">
          <Panel
            title={tr('DPS Distribution')}
            controls={
              <select
                id="dps-distribution"
                aria-label={tr('DPS distribution grouping')}
                value={distribution}
                onChange={(event) => setDistribution(event.target.value)}
              >
                <option value="character">{tr('Character')}</option>
                <option value="element">{tr('Element')}</option>
              </select>
            }
          >
            <div id={distribution === 'character' ? 'character-pie' : 'element-pie'}>
              <PieChart
                rows={
                  distribution === 'character'
                    ? a.actors.map((x) => ({
                        name: display.character(x.character_id),
                        value: x.dps[timeBasis]!.mean,
                        color: palette[x.slot % palette.length],
                      }))
                    : elementDpsRows(a.actors, timeBasis)
                }
                label="DPS"
              />
            </div>
          </Panel>
          <Panel title={tr('DPS by Field Time')}>
            <div
              id="field-dps"
              title={tr(
                'Mean total damage / mean field time (seconds), including off-field damage.',
              )}
            >
              {fieldActors.length > 0 && (
                <PieChart
                  rows={fieldActors.map((x) => ({
                    name: display.character(x.character_id),
                    value: x.damage.mean / x.field[timeBasis].mean,
                    color: palette[x.slot % palette.length],
                  }))}
                  label="DPS"
                />
              )}
              {noFieldActors.map((x) => (
                <p className="chart-note" key={x.slot}>
                  {tr('{0}: unavailable (no field time).', display.character(x.character_id))}
                </p>
              ))}
            </div>
          </Panel>
          <Panel title={tr('Target DPS Distribution')}>
            <div id="target-pie">
              <PieChart
                rows={a.targets.map((t, i) => ({
                  name: tr('Target') + ' ' + (t.target_index + 1),
                  value: t.dps[timeBasis]!.mean,
                  color: palette[i % palette.length],
                }))}
                label="DPS"
              />
            </div>
          </Panel>
        </div>
      ) : (
        <p className="unavailable">
          {timeBasis === 'relative' ? tr('Relative') : tr('Absolute')}
          {' ' + tr('DPS unavailable for this seed set.')}
        </p>
      )}
      <Panel
        title={
          kind === 'dps'
            ? tr('Character DPS')
            : kind === 'hits'
              ? tr('Character Damage Instances')
              : tr('Character Damage')
        }
        controls={
          <Select
            id="character-type"
            label={tr('Type')}
            value={kind}
            onChange={setKind}
            options={units}
          />
        }
      >
        <div id="character-chart">
          {field === 'dps' && !aggregateDps ? (
            <p className="unavailable">
              {timeBasis === 'relative' ? tr('Relative') : tr('Absolute')}
              {' ' + tr('DPS unavailable for this seed set.')}
            </p>
          ) : (
            <BarChart
              rows={[...a.actors]
                .map((x) => {
                  const stat = field === 'dps' ? x.dps[timeBasis]! : x[field]!;
                  return {
                    name: display.character(x.character_id),
                    value: stat.mean,
                    min: stat.min,
                    max: stat.max,
                    std: stat.std,
                    color: palette[x.slot % palette.length],
                  };
                })
                .sort((x, y) => x.value - y.value)}
              unit={kind === 'hits' ? 'damage instances' : kind === 'damage' ? 'damage' : 'DPS'}
            />
          )}
        </div>
      </Panel>
      <SourceDamagePanel result={result} timeBasis={timeBasis} {...sourceControls} />
    </>
  );
}
