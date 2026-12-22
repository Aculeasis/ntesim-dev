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
  assert.match(energy, /class="(?:two|three)-column energy-overview"/);
  assert.match(energy, /class="energy-details"/);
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
  assert.match(
    damage,
    /id="dps-distribution"[^>]*aria-label="DPS distribution grouping"[^>]*><option value="character" selected="">Character<\/option><option value="element">Element<\/option>/,
  );
  assert.match(damage, /<h2>DPS Distribution<\/h2>/);
  assert.match(damage, /class="three-column damage-distributions"/);
  assert.doesNotMatch(damage, /Character DPS Distribution|DPS by Character Element|Group by/);
  assert.match(damage, /id="character-pie"/);
  assert.doesNotMatch(damage, /id="element-pie"/);
  assert.match(damage, /DPS by Field Time/);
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
  const fieldRates = structuredClone(result);
  fieldRates.aggregate.actors = [
    {
      ...result.aggregate.actors[0],
      slot: 2,
      character_id: 'sakiri',
      damage: observed(1200),
      field: { relative: observed(3), absolute: observed(4) },
    },
    {
      ...result.aggregate.actors[0],
      slot: 0,
      character_id: 'mint',
      damage: observed(600),
      field: { relative: observed(6), absolute: observed(8) },
    },
    {
      ...result.aggregate.actors[0],
      slot: 3,
      character_id: 'zero',
      damage: observed(50),
      field: { relative: observed(0), absolute: observed(2) },
    },
    {
      ...result.aggregate.actors[0],
      slot: 1,
      character_id: 'iroi',
      damage: observed(0),
      field: { relative: observed(1), absolute: observed(1) },
    },
  ];
  const fieldCard = (trial: TrialResult, timeBasis: 'relative' | 'absolute') =>
    renderToStaticMarkup(<DamagePanels result={trial} timeBasis={timeBasis} />)
      .split('id="field-dps"')[1]
      ?.split('</section>')[0];
  const relativeField = fieldCard(fieldRates, 'relative')!;
  assert.match(relativeField, /Mean total damage \/ mean field time \(seconds\)/);
  assert.match(relativeField, /including off-field damage/);
  assert.match(relativeField, /class="pie-chart"/);
  assert.match(relativeField, /title="Sakiri: 400 DPS"/);
  assert.match(relativeField, /title="Mint: 100 DPS"/);
  assert.match(relativeField, /title="Iroi: 0 DPS"/);
  assert.match(relativeField, />80%<\/b>/);
  assert.match(relativeField, />20%<\/b>/);
  assert.match(relativeField, /Zero: unavailable \(no field time\)/);
  assert.doesNotMatch(relativeField, /NaN|Infinity|bar-error|>min |aria-label="Zero/);
  assert.match(relativeField, /background:#6eafe2/);
  const absoluteField = fieldCard(fieldRates, 'absolute')!;
  assert.match(absoluteField, /title="Sakiri: 300 DPS"/);
  assert.match(absoluteField, /title="Mint: 75 DPS"/);
  assert.match(absoluteField, /title="Zero: 25 DPS"/);
  assert.match(absoluteField, />75%<\/b>/);
  assert.match(absoluteField, />18\.8%<\/b>/);
  assert.match(absoluteField, />6\.3%<\/b>/);
  assert.doesNotMatch(absoluteField, /unavailable|NaN|Infinity/);
  for (const actor of fieldRates.aggregate.actors) actor.field.relative = observed(0);
  const noField = fieldCard(fieldRates, 'relative')!;
  assert.match(noField, /Sakiri: unavailable \(no field time\)/);
  assert.match(noField, /Iroi: unavailable \(no field time\)/);
  assert.doesNotMatch(noField, /pie-chart|NaN|Infinity/);
  fieldRates.aggregate.metrics.dps.relative = null;
  const unavailable = renderToStaticMarkup(<DamagePanels result={fieldRates} />);
  assert.match(unavailable, /Relative DPS unavailable for this seed set/);
  assert.doesNotMatch(unavailable, /id="field-dps"|id="character-pie"|id="element-pie"/);
  assert.match(fieldCard(fieldRates, 'absolute')!, /title="Sakiri: 300 DPS"/);
}
