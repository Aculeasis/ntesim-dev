import assert from 'node:assert/strict';
import { renderToStaticMarkup } from 'react-dom/server';
import { StackedBars } from '../src/components/charts/StackedBars';
import type { Series } from '../src/components/charts/models';
import type { ComponentProps } from 'react';
import { CharacterStats } from '../src/features/team/CharacterStats';
import { BarChart } from '../src/components/charts/BarChart';
import type { SourceExecution } from '../src/domain/contracts/source';
import type { ReplayModel } from '../src/domain/replay/model';
import { eventLogRows, logRowAt } from '../src/features/playback/eventLogRows';
import { EventDetails } from '../src/features/playback/EventDetails';
import {
  byExpiry,
  countdownSeconds,
  effects,
  resources,
} from '../src/features/playback/inspection';
import { SourceView } from '../src/components/ui/SourceView';
import { CombatStats, Stat } from '../src/features/playback/CombatStats';
import { StatePanel } from '../src/features/playback/StatePanel';
import { usePlayback } from '../src/features/playback/usePlayback';
export function stackedBars(rows: { name: string; values: number[] }[], series: Series[]) {
  return renderToStaticMarkup(<StackedBars rows={rows} series={series} />);
}
export function cardStats(actor: ComponentProps<typeof CharacterStats>['actor']) {
  return renderToStaticMarkup(<CharacterStats actor={actor} />);
}
export function horizontalBars(rows: ComponentProps<typeof BarChart>['rows']) {
  return renderToStaticMarkup(<BarChart rows={rows} />);
}

export function checkPartialCharge(model: ReplayModel, execution: SourceExecution) {
  const event = model.events.find((e) =>
    e.fanout?.recipients.every(
      (g) => g.gross === 0 && g.charge_remainder_before !== g.charge_remainder_after,
    ),
  );
  assert.ok(event);
  const detail = renderToStaticMarkup(
    <EventDetails execution={execution} event={event} timestamp="1s" />,
  );
  assert.match(detail, /partial charge/);
  assert.doesNotMatch(detail, /Energy gained|\(\+0\)|\d+\/\d+/);
}

export function checkTimepieceCharge(model: ReplayModel, execution: SourceExecution) {
  const event = model.events.find((e) => e.kind === 'shinku_passive1_back_charge' && e.owner === 3);
  assert.ok(event);
  assert.equal(event.actor, 'Hotori');
  assert.equal(event.action, 'Shinku Back Charge');
  assert.equal(event.grant?.retained, 1);
  const detail = renderToStaticMarkup(
    <EventDetails execution={execution} event={event} timestamp="3.25s" />,
  );
  assert.match(detail, /Shinku → Hotori/);
  assert.match(detail, /119\.5 → 120 \(\+0\.5\)/);
  assert.match(detail, /9\.5 overflow/);
}

export function checkFixedCritHits(model: ReplayModel, execution: SourceExecution) {
  const firstCoin = 'GE_Player_Chiichan073_Skill1_CoinDamage';
  const packet = (event: ReplayModel['events'][number]) =>
    event.hit && execution.report.metadata_catalog![event.hit.metadata_id].packet;
  const ids = ['ntesim.break.contribution', firstCoin, 'GE_Player_Chiichan073_Skill2_CoinDamage'];
  for (const id of ids) {
    const event = model.events.find(
      (e) => packet(e)?.damage_effect_id === id && packet(e)?.fixed_crit_rate === '0/1',
    );
    assert.ok(event);
    const detail = renderToStaticMarkup(
      <EventDetails execution={execution} event={event} timestamp="1s" />,
    );
    assert.match(detail, /Cannot crit/);
    assert.match(detail, /Before rounding/);
    assert.doesNotMatch(detail, /CRIT Rate|Critical damage|Non-critical damage/);
  }
  const guaranteed = model.events.find(
    (e) => packet(e)?.damage_effect_id === firstCoin && e.hit?.critical,
  );
  assert.ok(guaranteed);
  const detail = renderToStaticMarkup(
    <EventDetails execution={execution} event={guaranteed} timestamp="1s" />,
  );
  assert.match(detail, /100%/);
  assert.doesNotMatch(detail, /Cannot crit/);
}

export function checkCombatStats(model: ReplayModel) {
  const proc = model.events.find((e) => e.kind === 'lunarphase_proc')!;
  const state = model.inspectedState(model.stateAt(proc.time));
  const stats = model.request.actors.map((actor, slot) => {
    const { parts } = effects(model, state, slot, false);
    return renderToStaticMarkup(
      <CombatStats actor={actor} live={state.native.inspection[slot]} parts={parts} />,
    ).replace(/<[^>]*>/g, '');
  });
  // Six Charge Enhancement stacks at the first Lunarphase proc give both Cosmos owners 22.5%.
  assert.match(stats[0], /Full DMG Bonus20% \+69\.5%20% \+ 15% \+ 32% \+ 22\.5% = 89\.5%/);
  assert.match(stats[0], /Universal 25% \+ Cosmos 64\.5%/);
  assert.match(stats[0], /ATK1,626 \+901\.3.* = 2,527\.3/);
  // Akane's active Prism window contributes 20% Lakshana, excluding its attack-specific bonuses.
  assert.match(stats[1], /Full DMG Bonus20% \+35%20% \+ 15% \+ 20% = 55%/);
  assert.match(stats[1], /Universal 25% \+ Lakshana 30%/);
  assert.match(stats[2], /Full DMG Bonus20% \+37\.5%20% \+ 15% \+ 22\.5% = 57\.5%/);
  assert.match(stats[3], /Full DMG Bonus10% \+30%10% \+ 30% = 40%/);
  const loss = renderToStaticMarkup(<Stat name="DEF" base={100} value={90} parts={[-15]} />);
  assert.match(loss, /class="loss"> -10/);
  assert.match(loss, /100 − 15 \+ 5 = 90/);
}

export function checkReplayPanels(model: ReplayModel, execution: SourceExecution) {
  function EndStatePanel() {
    const playback = usePlayback(execution.request, execution.report, true);
    const state = model.cursorAt(model.horizon);
    return <StatePanel playback={{ ...playback, state }} />;
  }
  const markup = renderToStaticMarkup(<EndStatePanel />);
  assert.match(markup, /Recorded actor states/);
  assert.match(markup, /Combat stats/);
  assert.deepEqual(
    [20_000_000, 2_500_000, 1_005_000, 10_000, 9_999, 1, 0, null].map(countdownSeconds),
    ['20.00s', '2.50s', '1.01s', '0.01s', '<0.01s', '<0.01s', '0.00s', 'Permanent'],
  );
  assert.doesNotMatch(markup, /Undeclared|<pre|\d+\/\d+|exact ledgers/);
  const countdowns = [null, 12_000_000, 9001, 9000, 9001, null].map((remainingUs, id) => ({
    remainingUs,
    id,
  }));
  assert.deepEqual(
    countdowns.sort(byExpiry).map((entry) => entry.id),
    [3, 2, 4, 1, 0, 5],
  );
  const hit = model.events.find((e) => e.hit)!;
  const detail = renderToStaticMarkup(
    <EventDetails execution={execution} event={hit} timestamp="1s" />,
  );
  assert.match(detail, /View script/);
  assert.match(detail, /Non-critical damage/);
  assert.match(detail, /Copy/);
  assert.doesNotMatch(detail, /\d+\/\d+/);
  assert.deepEqual(
    resources({ fractional_resources: { 'hotori.timepiece': { current: '7/2' } } }),
    [],
  );
  const pool = 'hathor.express_delivery_power';
  assert.deepEqual(
    resources({
      ...execution.report.final_actor_states[0],
      resources: { [pool]: { current: 3 } },
      fractional_resources: { [pool]: { current: '7/2' } },
    }),
    [['Power', '3.5']],
  );
  const action = model.events.find((event) => event.admitted);
  assert.ok(action);
  assert.match(
    renderToStaticMarkup(<SourceView execution={execution} event={action} />),
    /Executed source/,
  );
  const log = eventLogRows(model.events, [...model.request.actors.map(({ slot }) => slot), null]);
  assert.equal(log.offsets.size, model.events.length);
  for (const row of log.rows) {
    for (const entry of row.cells.flat())
      assert.equal(logRowAt(log.rows, log.offsets.get(entry)!), log.rows.indexOf(row));
  }
  const finalRow = log.rows.at(-1);
  assert.ok(finalRow);
  assert.ok(new Set(log.rows.map(({ offset, end }) => end - offset)).size > 1);
  assert.equal(logRowAt(log.rows, finalRow.offset), log.rows.length - 1);
  assert.equal(logRowAt(log.rows, log.height - 1), log.rows.length - 1);
}
