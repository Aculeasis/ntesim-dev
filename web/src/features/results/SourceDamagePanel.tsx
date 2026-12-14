import { tr } from '../../domain/locale';
import type { TimeBasis } from '../../domain/contracts/clocks';
import { useState } from 'react';
import type { TrialResult } from '../../domain/contracts/trials';
import { display } from '../../domain/localization';
import { sourceLabel, resolveAbilityTitle } from '../../domain/reports/source-label';
import { palette } from '../../components/ui/format';
import { Panel, Select } from '../../components/ui/Panel';
import { BarChart } from '../../components/charts/BarChart';
import { ChartLegend } from '../../components/charts/ChartLegend';

export type SourceDamageProps = {
  result: TrialResult;
  timeBasis?: TimeBasis;
  sourceMode?: 'full' | 'comp';
  onSourceModeChange?: (mode: 'full' | 'comp') => void;
  sourceKind?: 'dps' | 'hits';
  onSourceKindChange?: (kind: string) => void;
};

function sourceRows(
  result: TrialResult,
  timeBasis: TimeBasis,
  selected: string,
  sourceField: 'hits' | 'dps',
  sourceMode: 'comp' | 'full',
) {
  const { aggregate: a, request } = result;
  const owner = (slot: number) =>
    tr('Owner:') +
    ' ' +
    display.character(request.actors.find((x) => x.slot === slot)!.character_id);
  const filteredSources = a.sources.filter(
    (s) => selected === 'all' || String(s.actor_index) === selected,
  );
  const statistic = (source: (typeof a.sources)[number]) =>
    sourceField === 'dps' ? source.dps[timeBasis]! : source.hits;
  if (sourceMode === 'comp') {
    const grouped = new Map<string, { actor_index: number; ability_id: string; value: number }>();
    for (const s of filteredSources) {
      const stat = statistic(s);
      const key = `${s.actor_index}:${s.ability_id}`;
      const existing = grouped.get(key);
      if (existing) {
        existing.value += stat.mean;
      } else {
        grouped.set(key, {
          actor_index: s.actor_index,
          ability_id: s.ability_id,
          value: stat.mean,
        });
      }
    }
    return [...grouped.values()]
      .map((g) => ({
        name: resolveAbilityTitle(g.ability_id),
        value: g.value,
        color: palette[g.actor_index % palette.length],
        detail: owner(g.actor_index),
      }))
      .sort((x, y) => y.value - x.value);
  }
  return filteredSources
    .map((s) => {
      const stat = statistic(s);
      return {
        name: sourceLabel(s),
        value: stat.mean,
        min: stat.min,
        max: stat.max,
        std: stat.std,
        color: palette[s.actor_index % palette.length],
        detail:
          owner(s.actor_index) + '\n' + tr('Ability: {0}\nEffect: {1}', s.ability_id, s.effect_id),
      };
    })
    .sort((x, y) => y.value - x.value);
}

export function SourceDamagePanel({
  result,
  timeBasis = 'relative',
  sourceMode: controlledSourceMode,
  onSourceModeChange,
  sourceKind: controlledSourceKind,
  onSourceKindChange,
}: SourceDamageProps) {
  const { aggregate: a, request } = result;
  const [uncontrolledSourceKind, setUncontrolledSourceKind] = useState('dps'),
    [selected, setSelected] = useState('all'),
    [uncontrolledSourceMode, setUncontrolledSourceMode] = useState<'full' | 'comp'>('full'),
    [expandedSources, setExpandedSources] = useState(false);

  const sourceMode = controlledSourceMode ?? uncontrolledSourceMode;
  const setSourceMode = (mode: 'full' | 'comp') => {
    if (onSourceModeChange) onSourceModeChange(mode);
    else setUncontrolledSourceMode(mode);
  };
  const sourceKind = controlledSourceKind ?? uncontrolledSourceKind;
  const setSourceKind = (kind: string) => {
    if (onSourceKindChange) onSourceKindChange(kind);
    else setUncontrolledSourceKind(kind);
  };
  const aggregateDps = a.metrics.dps?.[timeBasis] ?? null;
  const sourceField = sourceKind === 'hits' ? 'hits' : 'dps';
  const allSourceRows =
    sourceField === 'dps' && !aggregateDps
      ? null
      : sourceRows(result, timeBasis, selected, sourceField, sourceMode);
  const shouldFold = !!allSourceRows && allSourceRows.length >= 20;
  const visibleRows = shouldFold && !expandedSources ? allSourceRows.slice(0, 15) : allSourceRows;
  return (
    <Panel
      title={sourceKind === 'dps' ? tr('Source DPS') : tr('Source Damage Instances')}
      titleControl={
        <button
          type="button"
          className="time-basis-toggle"
          aria-label={tr('Source damage view mode')}
          onClick={() => setSourceMode(sourceMode === 'full' ? 'comp' : 'full')}
        >
          {sourceMode === 'full' ? tr('full') : tr('comp')}
        </button>
      }
      controls={
        <>
          <Select
            id="source-type"
            label={tr('Type')}
            value={sourceKind}
            onChange={setSourceKind}
            options={[
              ['dps', 'DPS'],
              ['hits', tr('Damage Instances')],
            ]}
          />
          <Select
            id="source-character"
            label={tr('Character')}
            value={selected}
            onChange={setSelected}
            options={[
              ['all', tr('All')],
              ...request.actors.map(
                (a) => [String(a.slot), display.character(a.character_id)] as [string, string],
              ),
            ]}
          />
        </>
      }
    >
      <div id="source-chart">
        <ChartLegend
          label={tr('Source damage owners')}
          series={request.actors
            .filter((actor) => selected === 'all' || String(actor.slot) === selected)
            .map((actor) => ({
              name: display.character(actor.character_id),
              color: palette[actor.slot % palette.length],
            }))}
        />
        {visibleRows ? (
          <>
            <BarChart rows={visibleRows} unit={sourceKind === 'dps' ? 'DPS' : tr('Instances')} />
            {shouldFold && (
              <button
                type="button"
                className="chart-expand-bar"
                aria-expanded={expandedSources}
                aria-label={
                  expandedSources ? tr('Collapse sources list') : tr('Expand sources list')
                }
                onClick={() => setExpandedSources((v) => !v)}
              >
                <span className="chart-expand-pill">
                  <svg
                    viewBox="0 0 24 24"
                    width="14"
                    height="14"
                    aria-hidden="true"
                    style={{ display: 'block' }}
                  >
                    <path
                      d={expandedSources ? 'M6 15l6-6 6 6' : 'M6 9l6 6 6-6'}
                      fill="none"
                      stroke="currentColor"
                      strokeWidth="2"
                      strokeLinecap="round"
                      strokeLinejoin="round"
                    />
                  </svg>
                </span>
              </button>
            )}
          </>
        ) : (
          <p className="unavailable">
            {timeBasis === 'relative' ? tr('Relative') : tr('Absolute')}
            {' ' + tr('DPS unavailable for this seed set.')}
          </p>
        )}
      </div>
    </Panel>
  );
}
