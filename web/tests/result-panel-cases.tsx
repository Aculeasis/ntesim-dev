import assert from 'node:assert/strict';
import { renderToStaticMarkup } from 'react-dom/server';
import { TimeChart } from '../src/components/charts/TimeChart';
import { PieChart } from '../src/components/charts/PieChart';
import { EnergyPanels } from '../src/features/results/EnergyPanels';
import { DamagePanels } from '../src/features/results/DamagePanels';
import { Summary } from '../src/features/results/Summary';
import type { TrialResult } from '../src/domain/contracts/trials';

export function checkResultPanels(result: TrialResult) {
  const observed = (v: number) => ({
    count: 1,
    min: v,
    max: v,
    mean: v,
    std: 0,
    p25: v,
    p50: v,
    p75: v,
  });
  // A victory during a cinematic can end before the relative clock advances.
  const aggregate = {
    ...result.aggregate,
    metrics: {
      ...result.aggregate.metrics,
      duration: observed(0),
      absolute_duration: observed(7.5),
    },
  };
  for (const stop of ['victory', 'time'] as const) {
    const request = { ...result.request, stop, relative_duration_us: 5_000_000 };
    const trial = { ...result, request, aggregate };
    const relative = renderToStaticMarkup(<Summary result={trial} />);
    const absolute = renderToStaticMarkup(<Summary result={trial} timeBasis="absolute" />);
    assert.match(relative, stop === 'victory' ? /duration <b>0s<\/b>/ : /duration <b>5s<\/b>/);
    assert.match(absolute, /duration <b>7\.5s<\/b>/);
  }
  const point = {
    time: 1.25,
    dps: { ...observed(10), min: 2, max: 20, std: 3, p25: 5, p50: 9, p75: 14 },
    cumulative: observed(125),
  };
  const time = renderToStaticMarkup(<TimeChart points={[point]} horizon={2.5} />);
  for (const text of [
    '1.25s',
    'mean 10',
    'std 3',
    'p25 5',
    'p50 9',
    'p75 14',
    'Simulation time (seconds)',
    'std-band',
  ])
    assert.ok(time.includes(text));
  assert.doesNotMatch(time, /NaN|Infinity/);
  assert.match(time, /class="stat-line stat-mean" points="[\d.]+,[\d.]+"/);
  const cumulative = renderToStaticMarkup(
    <TimeChart points={[point]} horizon={2.5} cumulative statKey="cumulative" />,
  );
  for (const series of ['min', 'max', 'p25', 'p50', 'p75'])
    assert.ok(cumulative.includes(`stat-${series}`));
  assert.doesNotMatch(cumulative, /std-band/);
  assert.match(
    renderToStaticMarkup(<TimeChart points={[]} horizon={0} />),
    /No delivered observations/,
  );
  const zeroTime = renderToStaticMarkup(
    <TimeChart points={[{ time: 1, dps: observed(0), cumulative: observed(0) }]} horizon={1} />,
  );
  assert.doesNotMatch(zeroTime, /NaN|Infinity/);
  assert.match(
    renderToStaticMarkup(<PieChart rows={[]} label="DPS" />),
    /No delivered observations/,
  );
  assert.match(
    renderToStaticMarkup(<PieChart rows={[{ name: 'Zero', value: 0 }]} label="DPS" />),
    /No delivered observations/,
  );
  const pie = renderToStaticMarkup(
    <PieChart rows={[{ name: '<script>', value: 12 }]} label="DPS" />,
  );
  assert.match(pie, /<circle/);
  assert.match(pie, /100%/);
  assert.doesNotMatch(pie, /<script>/);
  const resources = structuredClone(result);
  resources.aggregate.actors = [
    {
      ...resources.aggregate.actors[0],
      slot: 3,
      character_id: 'mint',
      actions: { invoke: observed(1), burst: observed(2), attack: observed(3) },
    },
    {
      ...resources.aggregate.actors[0],
      slot: 1,
      character_id: 'sakiri',
      actions: { arc: observed(1), qte: observed(2), skill: observed(3) },
    },
  ];
  const grant = (
    slot: number,
    source: (typeof resources.aggregate.energy_sources)[number]['source'],
    kind: string,
    [e, f, o]: number[],
  ) => ({
    actor_index: slot,
    source,
    kind,
    energy: observed(e),
    effective: observed(f),
    overflow: observed(o),
  });
  resources.aggregate.energy_sources = [
    grant(3, 'mint_hit', 'mint_hit_energy', [7, 5, 2]),
    grant(1, 'mint_hit', 'mint_hit_energy', [11, 8, 3]),
    grant(1, 'sakiri_hit', 'sakiri_hit_energy', [5, 5, 0]),
    grant(1, 'sakiri_hit', 'sakiri_direct_packet_energy_grant', [13, 9, 4]),
    grant(1, 'sakiri_hit', 'sakiri_riposte_energy_grant', [6, 6, 0]),
    grant(1, 'sakiri_hit', 'sakiri_unmapped_ordinary_variant', [4, 4, 0]),
  ];
  const energy = renderToStaticMarkup(<EnergyPanels result={resources} />);
  const actions = energy.split('id="action-chart"')[1].split('</section>')[0];
  assert.match(energy, /id="actions-view"[^>]*><option value="counts" selected="">Counts/);
  assert.match(actions, />Attack<.*>Skill<.*>Ult<.*>QTE<.*>Arc<.*>Other</);
  assert.match(actions, /aria-label="Sakiri QTE 2 admitted actions"/);
  for (const text of [
    'Gross 46',
    'Retained 37',
    'Overflow 9',
    'Mint ordinary hit',
    'Sakiri ordinary hit',
    'Sakiri direct packet',
    'Sakiri Riposte',
    'Mint 7 energy',
    'Sakiri 11 energy',
    '#65cdb6',
    '#eadb37',
    'Row total: 18',
  ])
    assert.ok(energy.includes(text), text);
  assert.equal(
    (energy.match(/class="chart-name" title="Sakiri ordinary hit"/g) || []).length,
    1,
    'Identically labeled energy sources must merge into a single chart row',
  );
  const damage = renderToStaticMarkup(<DamagePanels result={result} />);
  assert.match(damage, /Damage Timeline \(absolute time\)/);
  assert.match(damage, /Damage per second/);
  assert.match(damage, /Cumulative Damage/);
  assert.match(damage, /DPS by Character Element/);
  assert.match(damage, /Owner: Mint/);
  assert.match(
    damage,
    /<div class="panel-title-group"><h2>Source DPS<\/h2><button[^>]*class="time-basis-toggle"[^>]*aria-label="Source damage view mode"[^>]*>full<\/button><\/div>/,
  );
  const compactDamage = renderToStaticMarkup(<DamagePanels result={result} sourceMode="comp" />);
  assert.match(
    compactDamage,
    /<div class="panel-title-group"><h2>Source DPS<\/h2><button[^>]*class="time-basis-toggle"[^>]*aria-label="Source damage view mode"[^>]*>comp<\/button><\/div>/,
  );
  assert.doesNotMatch(compactDamage, /class="bar-error"/);
  assert.ok(
    damage.indexOf('Damage Timeline (absolute time)') < damage.indexOf('Cumulative Damage'),
  );
}
