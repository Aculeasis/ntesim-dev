import assert from 'node:assert/strict';
import { compileNte, getPresetSource, editOptions, engine } from './native-compiler.ts';
import { statRows } from '../src/features/team/stat-rows.ts';
import { AddedModifiers, AddedStats, readAdditions } from '../src/features/team/AddedStats.tsx';
import { horizontalBars, cardStats } from './render-helpers.tsx';
import { distributionModel } from '../src/components/charts/models.ts';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { Targets } from '../src/features/results/Targets.tsx';
import { DamagePanels, elementDpsRows } from '../src/features/results/DamagePanels.tsx';
import { Summary } from '../src/features/results/Summary.tsx';
import { checkFieldTimeControls } from './field-time-cases.mjs';
import { ResultsPage } from '../src/features/results/ResultsPage.tsx';
import { elementColors, palette } from '../src/components/ui/format.ts';
import { importReportFile, serializeReportBundle } from '../src/infrastructure/storage/files.ts';
import { checkPortableReportImports } from './report-import-cases.mjs';
import { checkCompactSourceDamage } from './compact-source-cases.mjs';
const base = getPresetSource('s1').replace('mint attack;', 'mint attack:5;');
const source = '# kept comment\n' + base.replace('mint attack:5;', 'repeat 5 { mint attack; }');
const changed = editOptions(source, { iteration: 30, seed: 120, crit: 'random' }),
  c = compileNte(changed);
assert.equal(c.trials, 30);
assert.equal(c.request.seed, 120);
assert.equal(c.optionRanges.filter((r) => r.name === 'iteration').length, 1);
assert.deepEqual(c.request.actions, compileNte(base).request.actions);
assert.ok(changed.startsWith('# kept comment\n'));
assert.ok(changed.includes('repeat 5 { mint attack; }'));
const commented = source.replace(
  'options iteration',
  '# options is a keyword in this comment\noptions iteration',
);
assert.equal(
  compileNte(editOptions(commented, { seed: 1234, iteration: 12, crit: 'random' })).request.seed,
  1234,
);
assert.equal(editOptions(changed, { seed: 120 }), changed);
assert.throws(() => editOptions(base, { crit: 'expected' }), /crit must be fixed or random/);
assert.throws(() => editOptions(base, { editor_font: 18 }), /Unsupported option/);
assert.throws(() => editOptions(base, { time_unit: 'frames' }), /Unsupported option/);
assert.doesNotMatch(
  cardStats(engine.inspectScript(changed).party.actors[0]),
  /Build contributions|Exact build and initial resources|title="Exact:|<pre/,
);
const actor = structuredClone(engine.inspectScript(changed).party.actors[0]);
const zero = '0/1';
Object.assign(actor.static_stats, {
  damage_bonus: zero,
  elemental_bonus: zero,
  elemental_bonuses: { NATURE: zero, COSMOS: zero },
  healing_bonus: zero,
  shield_bonus: zero,
  mental_damage_bonus: zero,
  cycle_intensity: zero,
  break_intensity: zero,
  break_efficiency_multiplier: '2/2',
});
Object.assign(actor, {
  charge_efficiency: '3/3',
  initial_hp: actor.static_stats.hp,
  initial_energy: 0,
  initial_cycle: 0,
  initial_resources: {},
});
const emptyStats = cardStats(actor).split('</table>')[0];
assert.doesNotMatch(emptyStats, /Base (ATK|HP|DEF)/);
for (const label of ['HP', 'ATK', 'DEF']) assert.ok(emptyStats.includes(label + '</td>'));
assert.match(emptyStats, /CRIT Rate/);
assert.doesNotMatch(
  emptyStats,
  /DMG Bonus|Healing Bonus|Shield Bonus|Intensity|Efficiency|Starting HP|Starting Energy|Starting Cycle/,
);
Object.assign(actor.static_stats, {
  damage_bonus: '-1/5',
  elemental_bonuses: { NATURE: '3/10' },
  break_efficiency_multiplier: '9/10',
});
actor.charge_efficiency = '9/10';
assert.doesNotMatch(cardStats(actor), /Charge Efficiency/);
actor.charge_efficiency = '3/2';
const changedStats = cardStats(actor);
assert.match(changedStats, /Universal DMG Bonus<\/td><td>-20%/);
assert.match(changedStats, /Anima DMG Bonus<\/td><td>30%/);
assert.match(changedStats, /Break Efficiency Multiplier<\/td><td>0.9/);
assert.match(changedStats, /Charge Efficiency<\/td><td>150%<\/td>/);
const baseline = structuredClone(actor);
baseline.static_stats.crit_damage_bonus = '1/1';
actor.static_stats.crit_damage_bonus = '11/10';
baseline.charge_efficiency = '5/4';
baseline.static_stats.elemental_bonuses.COSMOS = '1/4';
const compared = statRows(actor, baseline);
for (const label of ['Base ATK', 'Base HP', 'Base DEF'])
  assert.ok(compared.some((row) => row.label === label));
const delta = (label) => compared.find((row) => row.label === label).change;
assert.equal(delta('CRIT DMG').percent, '+5%');
assert.equal(delta('Charge Efficiency').percent, '+20%');
assert.equal(delta('Cosmos DMG Bonus').percent, '−20%');
assert.equal(delta('CRIT Rate'), undefined);
const additions = new FormData();
additions.set('atk', '1/3');
additions.set('hp', '0');
additions.set('def', '');
additions.set('crit_rate', '3,31');
assert.deepEqual(readAdditions(additions), { atk: '1/3', hp: '0/1', crit_rate: '331/10000' });
additions.set('crit_rate', '-1');
assert.throws(() => readAdditions(additions), /nonnegative/);
const modifierInputs = new FormData();
modifierInputs.set('burst_damage_bonus', '30');
modifierInputs.set('summon_damage_bonus', '15');
modifierInputs.set('resistance_penetration', '25');
modifierInputs.set('mental_penetration', '0');
modifierInputs.set('chaos_penetration', '');
const modifierValues = readAdditions(modifierInputs);
assert.deepEqual(modifierValues, {
  burst_damage_bonus: '3/10',
  summon_damage_bonus: '3/20',
  resistance_penetration: '1/4',
  mental_penetration: '0/1',
});
const additionEditor = renderToStaticMarkup(createElement(AddedStats, { values: modifierValues }));
const regularFields = additionEditor.split('<div inert="">')[0];
const modifierFields = renderToStaticMarkup(
  createElement(AddedModifiers, { values: modifierValues }),
);
assert.doesNotMatch(
  regularFields,
  /name="(?:burst_damage_bonus|summon_damage_bonus|resistance_penetration|mental_penetration)"/,
);
assert.match(modifierFields, /name="mental_penetration"[^>]*value="0"/);
assert.match(modifierFields, /name="resistance_penetration"[^>]*value="25"/);
assert.match(modifierFields, /name="summon_damage_bonus"[^>]*value="15"/);
assert.equal((modifierFields.match(/<input /g) ?? []).length, 12);
assert.match(additionEditor, /aria-pressed="true">stats<\/button>/);
assert.match(additionEditor, /<strong>Added<\/strong>/);
assert.doesNotMatch(additionEditor, /<button[^>]*>Added(?: stats)?<\/button>/);
assert.doesNotMatch(additionEditor, /<strong>Added stats<\/strong>/);
assert.doesNotMatch(additionEditor, /Leave blank to omit/);
assert.match(modifierFields, /<h3[^>]*>Resistance penetration</);
assert.match(modifierFields, /All types<input[^>]*name="resistance_penetration"/);
assert.doesNotMatch(modifierFields, /<strong>Damage bonuses<\/strong>/);
assert.match(additionEditor, /<div inert=""><div class="modifier-fields">/);
assert.match(additionEditor, /<div class="added-stats-panels">/);
assert.doesNotMatch(
  modifierFields,
  /Permanent additions for this character|Leave blank|Blank channels inherit/,
);
const model = distributionModel([{ dps: 0 }, { dps: 10 }, { dps: 10 }, { dps: 20 }, { dps: 30 }]);
assert.equal(
  model.bins.reduce((n, b) => n + b.count, 0),
  5,
);
assert.deepEqual([model.mean, model.p25, model.p50, model.p75], [14, 10, 10, 20]);
assert.equal(distributionModel([{ dps: 5 }, { dps: null }]), null);
const durationRows = [
  { relative_elapsed_us: 120_000_000, absolute_elapsed_us: 140_000_000 },
  { relative_elapsed_us: 120_000_000, absolute_elapsed_us: 150_000_000 },
];
assert.equal(distributionModel(durationRows, 'duration').mean, 120);
assert.equal(distributionModel(durationRows, 'absolute_duration').mean, 145);

assert.equal(distributionModel(Array(20).fill({ dps: 0 })).bins[0].count, 20);
assert.doesNotMatch(
  horizontalBars([{ name: 'x', value: 18, min: 18, max: 18, std: 0 }]),
  /bar-error/,
);
const target = structuredClone(c.request.targets[0]);
target.resistance = '1/5';
target.elemental_resistances = {
  NATURE: '3/10',
  PSYCHE: '1/10',
  MENTAL: '0/1',
};
const targets = renderToStaticMarkup(createElement(Targets, { targets: [target] }));
assert.match(targets, /Anima resistance: 30% \(element override\)/);
assert.match(targets, /Psyche resistance: 10%/);
assert.match(targets, /Cosmos resistance: 20% \(base resistance\)/);
assert.equal((targets.match(/class="target-resistance"/g) || []).length, 6);
assert.match(targets, /Mental resistance: 0% \(mental%\)/);
assert.match(targets, /elements_mental.webp/);
delete target.elemental_resistances.MENTAL;
assert.match(
  renderToStaticMarkup(createElement(Targets, { targets: [target] })),
  /Mental resistance: 20% \(base resistance\)/,
);
assert.deepEqual(elementColors, {
  Anima: '#62d8b1',
  Incantation: '#f45e88',
  Cosmos: '#e4e8d5',
  Chaos: '#a992e8',
  Lakshana: '#ecdb68',
  Psyche: '#64c4e5',
  Mental: '#f483df',
});
const distributionActors = [
  {
    character_id: 'character:1039',
    dps: { relative: { mean: 80 }, absolute: { mean: 50 } },
    mental_dps: { relative: { mean: 30 }, absolute: { mean: 20 } },
  },
  {
    character_id: 'character:1004',
    dps: { relative: { mean: 20 }, absolute: { mean: 10 } },
    mental_dps: { relative: { mean: 20 }, absolute: { mean: 10 } },
  },
];
for (const [basis, value] of [
  ['relative', 50],
  ['absolute', 30],
]) {
  assert.deepEqual(elementDpsRows(distributionActors, basis), [
    { name: 'Psyche', value, color: elementColors.Psyche },
    { name: 'Mental', value, color: elementColors.Mental },
  ]);
}
assert.deepEqual(
  elementDpsRows([{ ...distributionActors[0], mental_dps: { relative: { mean: 0 } } }], 'relative'),
  [{ name: 'Psyche', value: 80, color: elementColors.Psyche }],
);
const result = {
  aggregate: { actors: [], timeline: [], sources: [], targets: [], metrics: {} },
  request: engine.compileSource(getPresetSource('s5')).compiled.request,
};
const damageMarkup = renderToStaticMarkup(createElement(DamagePanels, { result }));
const legend = damageMarkup.match(/aria-label="Source damage owners">([\s\S]*?)<\/div>/)[1];
for (const name of ['Mint', 'Sakiri', 'Zero', 'Iroi']) assert.ok(legend.includes(name));
assert.equal((legend.match(/role="listitem"/g) || []).length, 4);

checkCompactSourceDamage();
const healingSource =
  'options duration=10 iteration=2; iroi char lvl=80/80 awakening=0 talent=1 start_hp%=0.99; target hp=100000000 def=0 resist%=0; active iroi; iroi skill; wait_until(10);';
const artifact = engine.compileSource(healingSource).compiled;
const execution = engine.runSourceSample({ compiled: artifact, seed: 42 });
const support = engine.invoke('aggregate_trials', {
  request: execution.request,
  total: 2,
  reports: [execution.report],
  elapsed_ms: 0,
}).data;
assert.ok(support.aggregate.metrics.hps.relative.mean > 0);
assert.equal(
  support.aggregate.metrics.hps.relative.mean,
  support.aggregate.metrics.gross_healing.mean / 10,
);
assert.equal(support.samples[0].hps.relative, support.aggregate.metrics.hps.relative.mean);
assert.equal(support.samples[0].shp.relative, 0);
assert.equal(support.aggregate.metrics.shp.relative.mean, 0);
const hpsDist = distributionModel(support.samples, 'hps');
assert.deepEqual([hpsDist.count, hpsDist.min], [1, support.samples[0].hps.relative]);
const shpDist = distributionModel(support.samples, 'shp');
assert.deepEqual([shpDist.count, shpDist.min], [1, 0]);

const shieldSource =
  'options duration=10 iteration=2; adler char lvl=80/80 awakening=0 talent=8 start_energy=0; target hp=100000000 def=0 resist%=0; active adler; adler skill; wait_until(10);';
const shieldArtifact = engine.compileSource(shieldSource).compiled;
const shieldExecution = engine.runSourceSample({ compiled: shieldArtifact, seed: 42 });
const shieldSupport = engine.invoke('aggregate_trials', {
  request: shieldExecution.request,
  total: 2,
  reports: [shieldExecution.report],
  elapsed_ms: 0,
}).data;
assert.ok(shieldSupport.aggregate.metrics.shp.relative.mean > 0);
assert.equal(
  shieldSupport.samples[0].shp.relative,
  shieldSupport.aggregate.metrics.shp.relative.mean,
);
assert.equal(shieldSupport.aggregate.metrics.shield_absorbed.mean, 0);
const adlerShpDist = distributionModel(shieldSupport.samples, 'shp');
assert.deepEqual(
  [adlerShpDist.count, adlerShpDist.min],
  [1, shieldSupport.samples[0].shp.relative],
);

const renderSummary = (metrics, timeBasis = 'relative') =>
  renderToStaticMarkup(
    createElement(Summary, {
      result: { request: execution.request, aggregate: { ...support.aggregate, metrics } },
      timeBasis,
    }),
  );
const metrics = support.aggregate.metrics;
const summary = renderSummary(metrics);
for (const re of [
  /Damage Per Second \(DPS\)/,
  /aria-label="Damage per second time basis"/,
  /<button[^>]*aria-label="Damage per second time basis"[^>]*>relative<\/button>/,
  /Healing Per Second \(HPS\)/,
  /Effective Shield HP \(SHP\)/,
  /HP\/s/,
  /HP/,
])
  assert.match(summary, re);
for (const re of [
  /Includes overheal/,
  /Time-averaged available shield capacity/,
  /Effective Healing Per Second/,
  /Shield Absorption Per Second/,
  /tooltip|caption|<select|<option/i,
])
  assert.doesNotMatch(summary, re);

const grids = (html) => (html.match(/class="stat-grid"/g) ?? []).length;
assert.match(summary, /Sim Duration/);
assert.equal(grids(summary), 3);
const noSupport = { ...metrics, hps: metrics.shp };
const hidden = renderSummary(noSupport);
assert.doesNotMatch(hidden, /Healing Per Second|Effective Shield HP|Sim Duration/);
assert.equal(grids(hidden), 3);
const varying = { count: 2, min: 1, max: 3, mean: 2, std: 1, p25: 1.5, p50: 2, p75: 2.5 };
for (const key of ['hps', 'shp']) {
  const changed = { ...metrics[key], relative: varying };
  assert.equal(grids(renderSummary({ ...noSupport, [key]: changed })), 6);
}
const clocks = { ...noSupport, absolute_duration: varying };
assert.doesNotMatch(renderSummary(clocks), /Sim Duration/);
assert.equal(grids(renderSummary(clocks, 'absolute')), 6);
const unavailable = renderSummary({ ...noSupport, hps: { ...metrics.hps, relative: null } });
assert.match(unavailable, /Not available in this partial model/);
assert.equal(grids(unavailable), 5);

const summaryAbsolute = renderSummary(metrics, 'absolute');
assert.match(
  summaryAbsolute,
  /<button[^>]*aria-label="Damage per second time basis"[^>]*>absolute<\/button>/,
);
assert.doesNotMatch(summaryAbsolute, /tooltip|caption|<select|<option/i);

const reportState = {
  source: healingSource,
  status: 'stopped',
  failure: null,
  failedTrial: null,
  result: {
    compiled: artifact,
    party: engine.inspectScript(healingSource).party,
    request: execution.request,
    aggregate: support.aggregate,
    samples: support.samples,
    report: execution.report,
    actionLocations: [],
    occurrences: [],
    warnings: [],
    trials: 2,
    partial: true,
  },
};
const exportedReportJson = serializeReportBundle(reportState);
const importedReport = await importReportFile(
  { name: 'report.json', size: exportedReportJson.length, text: async () => exportedReportJson },
  engine,
);
assert.equal(importedReport.source, healingSource);
assert.ok(importedReport.result.aggregate);

await checkPortableReportImports(reportState, importedReport, engine);
await checkFieldTimeControls(execution, support, engine, exportedReportJson);

const baseRun = {
  status: 'completed',
  source: base,
  controller: null,
  stage: 'Completed',
  progress: 100,
  failure: null,
  failedTrial: null,
  cancel: () => {},
  resume: () => {},
  run: async () => {},
  loadReport: () => {},
};
const resultsMarkup = renderToStaticMarkup(
  createElement(ResultsPage, {
    run: { ...baseRun, result: importedReport.result, runId: 'test-run' },
    onExportFile: () => {},
    onBusy: () => {},
    busy: false,
  }),
);
assert.match(resultsMarkup, /Target Information/);
assert.match(
  resultsMarkup,
  /<div class="panel-title-group"><h2>Source DPS<\/h2><button type="button" class="time-basis-toggle" aria-label="Source damage view mode">full<\/button><\/div>/,
);

const targetsMarkup = renderToStaticMarkup(
  createElement(Targets, { targets: execution.request.targets }),
);
assert.match(targetsMarkup, /class="target-header-line"/);
assert.match(targetsMarkup, /Target 1:/);

const multiTargetResult = structuredClone(importedReport.result);
multiTargetResult.request.targets = [
  ...execution.request.targets,
  { ...execution.request.targets[0], target_index: 1 },
  { ...execution.request.targets[0], target_index: 2 },
];
const multiTargetMarkup = renderToStaticMarkup(
  createElement(ResultsPage, {
    run: { ...baseRun, result: multiTargetResult, runId: 'multi-run' },
    onExportFile: () => {},
    onBusy: () => {},
    busy: false,
  }),
);
assert.doesNotMatch(multiTargetMarkup, /Target Information/);

await assert.rejects(
  () => importReportFile({ name: 'bad.nte', size: 10, text: async () => 'not json' }, engine),
  /JSON format/,
);
await assert.rejects(
  () =>
    importReportFile(
      { name: 'no-aggregate.json', size: 20, text: async () => JSON.stringify({ source: base }) },
      engine,
    ),
  /simulation report data/,
);

console.log(
  'Report controls: one options declaration, source/comment/loop preservation, separate editor preferences, histogram, import script/report and source edits passed',
);
