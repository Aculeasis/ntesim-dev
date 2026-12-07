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
import { SourceView } from '../src/features/playback/SourceView';
import { StatePanel } from '../src/features/playback/StatePanel';
import { usePlayback } from '../src/features/playback/usePlayback';
export function stackedBars(rows: { name: string; values: number[] }[], series: Series[]) {
  return renderToStaticMarkup(<StackedBars rows={rows} series={series} />);
}
export function cardStats(actor: ComponentProps<typeof CharacterStats>['actor'], mode = 'total') {
  return renderToStaticMarkup(<CharacterStats actor={actor} mode={mode} />);
}
export function horizontalBars(rows: ComponentProps<typeof BarChart>['rows']) {
  return renderToStaticMarkup(<BarChart rows={rows} />);
}

export function checkReplayPanels(model: ReplayModel, execution: SourceExecution) {
  function EndStatePanel() {
    const playback = usePlayback(execution.request, execution.report, true);
    const state = model.stateAt(model.horizon);
    return <StatePanel playback={{ ...playback, state }} />;
  }
  assert.match(renderToStaticMarkup(<EndStatePanel />), /Recorded actor states/);
  const action = model.events.find((event) => event.admitted);
  assert.ok(action);
  assert.match(
    renderToStaticMarkup(<SourceView execution={execution} event={action} />),
    /Select source range/,
  );
  const log = eventLogRows(
    model.events,
    model.request.actors.map(({ slot }) => slot),
  );
  const finalRow = log.rows.at(-1);
  assert.ok(finalRow);
  assert.ok(new Set(log.rows.map(({ offset, end }) => end - offset)).size > 1);
  assert.equal(logRowAt(log.rows, finalRow.offset), log.rows.length - 1);
  assert.equal(logRowAt(log.rows, log.height - 1), log.rows.length - 1);
}
