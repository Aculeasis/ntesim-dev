import type { DamageInterval } from '../../domain/replay/events';
import { useState } from 'react';
import { english } from '../../domain/localization';
import { CATALOG } from '../../domain/catalog';
import { palette, elementColors } from '../../components/ui/format';
import { Panel, Select } from '../../components/ui/Panel';
import { TimeChart } from '../../components/charts/TimeChart';
import { PieChart } from '../../components/charts/PieChart';
import { BarChart } from '../../components/charts/BarChart';
import { SourceDamagePanel, type SourceDamageProps } from './SourceDamagePanel';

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
    [kind, setKind] = useState('dps');
  const elements = new Map<string, number>();
  const element = (id: string) => CATALOG.characters.find((c) => c.id === id)?.element || 'Unknown';
  for (const x of a.actors) {
    const name = element(x.character_id);
    const dpsStat = x.dps?.[timeBasis];
    if (dpsStat) elements.set(name, (elements.get(name) || 0) + dpsStat.mean);
  }
  const aggregateDps = a.metrics.dps?.[timeBasis] ?? null;
  const field = kind === 'hits' ? 'hits' : kind === 'dps' ? 'dps' : 'damage';
  const units: [string, string][] = [
    ['dps', 'DPS'],
    ['damage', 'Damage'],
    ['hits', 'Damage instances'],
  ];
  return (
    <>
      <div className="report-timelines">
        <Panel
          title="Damage Timeline (absolute time)"
          controls={
            <Select
              id="timeline-type"
              label="Type"
              value={timeline}
              onChange={setTimeline}
              options={[
                ['dps', 'Damage per second'],
                ['cumulative', 'Cumulative Damage'],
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
              label={timeline === 'cumulative' ? 'Cumulative damage' : 'Damage per second'}
            />
          </div>
        </Panel>
      </div>
      {aggregateDps ? (
        <div className="three-column">
          <Panel title="Character DPS Distribution">
            <div id="character-pie">
              <PieChart
                rows={a.actors.map((x) => ({
                  name: english.character(x.character_id),
                  value: x.dps[timeBasis]!.mean,
                  color: palette[x.slot % palette.length],
                }))}
                label="DPS"
              />
            </div>
          </Panel>
          <Panel title="DPS by Character Element">
            <div id="element-pie">
              <PieChart
                rows={[...elements].map(([name, value]) => ({
                  name,
                  value,
                  color: elementColors[name],
                }))}
                label="DPS"
              />
            </div>
          </Panel>
          <Panel title="Target DPS Distribution">
            <div id="target-pie">
              <PieChart
                rows={a.targets.map((t, i) => ({
                  name: 'Target ' + (t.target_index + 1),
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
          {timeBasis === 'relative' ? 'Relative' : 'Absolute'} DPS unavailable for this seed set.
        </p>
      )}
      <Panel
        title={
          kind === 'dps'
            ? 'Character DPS'
            : kind === 'hits'
              ? 'Character Damage Instances'
              : 'Character Damage'
        }
        controls={
          <Select
            id="character-type"
            label="Type"
            value={kind}
            onChange={setKind}
            options={units}
          />
        }
      >
        <div id="character-chart">
          {field === 'dps' && !aggregateDps ? (
            <p className="unavailable">
              {timeBasis === 'relative' ? 'Relative' : 'Absolute'} DPS unavailable for this seed
              set.
            </p>
          ) : (
            <BarChart
              rows={[...a.actors]
                .map((x) => {
                  const stat = field === 'dps' ? x.dps[timeBasis]! : x[field]!;
                  return {
                    name: english.character(x.character_id),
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
