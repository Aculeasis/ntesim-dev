import { useMemo, useState } from 'react';
import { Dialog } from '../../components/ui/Dialog';
import { format } from '../../components/ui/format';
import type { RunStatus } from '../simulation/useSimulation';
import { RunPicker } from './RunPicker';
import { usePair, type HistoryState } from './useHistory';
import { Glyph } from './parts';
import { Metrics, Characters, Sources } from './Panels';
import { Distribution } from './Distribution';
import { scriptChanges } from './changes';

export function ComparePage({
  history,
  status,
  imported,
  onSimulator,
}: {
  history: HistoryState;
  status: RunStatus;
  imported: boolean;
  onSimulator: () => void;
}) {
  const { a, b, rows, warning, temporary, saving } = history;
  const { pair, error } = usePair(history);
  const [dialog, open] = useState<'changes' | 'clear'>();
  const close = () => open(undefined);
  const changes = useMemo(
    () => (pair ? scriptChanges(pair[0].source, pair[1].source) : []),
    [pair],
  );
  const bytes = rows.reduce((n, r) => n + r.bytes, 0);
  const notice = imported
    ? 'Run a saved local script to add it to history. Temporary shared drafts and imported reports are excluded.'
    : saving
      ? 'Saving run…'
      : status === 'running'
        ? 'Simulation in progress. Showing saved runs.'
        : status !== 'idle' && !history.current && !history.recorded
          ? 'This run was not saved. Only completed, modeled runs with relative DPS are eligible.'
          : '';
  return (
    <div className="compare-view">
      <div className="heading">
        <div>
          <h1>Run comparison</h1>
          {a && pair ? (
            <div className="context">
              <span>
                <Glyph name="verify" size={14} />
                {format(a.count)} {a.count === 1 ? 'pair' : 'pairs'}
              </span>
              <span>
                {a.count === 1
                  ? 'Seed ' + a.first
                  : `Seeds ${a.first}–${BigInt(a.first) + BigInt(a.count) - 1n}`}
              </span>
              <span>
                {a.victory ? 'Victory · up to ' : ''}
                {a.limit / 1e6}s
              </span>
              <span>Relative</span>
              <span>
                {a.targets} target{a.targets === 1 ? '' : 's'}
              </span>
            </div>
          ) : (
            <p>Compare completed runs using the same seeds and conditions.</p>
          )}
        </div>
        {!!rows.length && (
          <div className="row">
            <button
              id="compare-changes"
              className="btn ghost"
              onClick={() => open('changes')}
              disabled={!pair}
            >
              <Glyph name="diff" />
              View changes ({changes.length})
            </button>
            <button className="btn" onClick={() => b && void history.pin(b.id)} disabled={!b}>
              <Glyph name="pin" />
              Set B as baseline
            </button>
          </div>
        )}
      </div>
      <div className="stack">
        {temporary && (
          <div role="status">
            Browser storage unavailable. Changes to comparison history will only last for this
            session.
          </div>
        )}
        {(warning || notice) && <div role="status">{warning || notice}</div>}
        {!!rows.length && (
          <div className="pair-bar run-pair">
            <RunPicker history={history} side="A" />
            <button className="swap" disabled={!b} aria-label="Swap A and B" onClick={history.swap}>
              <Glyph name="swap" size={20} />
            </button>
            <RunPicker history={history} side="B" />
          </div>
        )}
        {pair ? (
          <>
            <Metrics a={pair[0]} b={pair[1]} />
            <div className="grid two overview-graphs">
              <Distribution a={pair[0]} b={pair[1]} />
              <Characters a={pair[0]} b={pair[1]} />
            </div>
            <Sources key={a?.context} a={pair[0]} b={pair[1]} />
          </>
        ) : (
          <section className="panel compare-empty" role="status">
            <h2>
              {error ||
                (!a ? 'Start with a baseline' : !b ? 'Choose a second run' : 'Loading comparison…')}
            </h2>
            {!error && !b && (
              <>
                <p>
                  {!a
                    ? 'Your first completed run becomes A. Change your build or rotation and run again to see the difference.'
                    : 'Run another simulation with the same team, conditions and seeds, or choose an earlier run in B.'}
                </p>
                <button className="btn" onClick={onSimulator}>
                  Open Simulator <Glyph name="arrow" />
                </button>
              </>
            )}
          </section>
        )}
        <div className="row between compare-storage">
          <span>
            {format(rows.length)} runs ·{' '}
            {bytes < 1048576
              ? format(bytes / 1024, 1) + ' KiB'
              : format(bytes / 1048576, 1) + ' MiB'}{' '}
            · Scripts and comparison data stored locally
          </span>
          {history.store.canClear && <button onClick={() => open('clear')}>Clear history</button>}
        </div>
      </div>
      {dialog === 'changes' && pair && (
        <Dialog id="script-changes" title="Script changes" onClose={close}>
          <p>
            A · {a?.name} #{a?.id} → B · {b?.name} #{b?.id}
          </p>
          {changes.length ? (
            <pre>
              {changes.map((line, i) => (
                <span className={'side' + line.side} key={i}>
                  {line.side} {line.number} {line.side === 'A' ? '−' : '+'} {line.value}
                  {'\n'}
                </span>
              ))}
            </pre>
          ) : (
            <p>Identical scripts.</p>
          )}
        </Dialog>
      )}
      {dialog === 'clear' && (
        <Dialog id="clear-comparisons" title="Clear comparison history?" onClose={close}>
          <p>
            Remove all saved comparison runs and their script copies, including the pinned baseline.
            Your editor, saved scripts and current results will stay intact.
          </p>
          <div className="row">
            <button onClick={close}>Cancel</button>
            <button
              onClick={() => {
                void history.clear();
                close();
              }}
            >
              Clear history
            </button>
          </div>
        </Dialog>
      )}
    </div>
  );
}

export function PinBaseline({
  history,
  busy,
  onCompare,
}: {
  history: HistoryState;
  busy: boolean;
  onCompare: () => void;
}) {
  return (
    <button
      id="pin-baseline"
      disabled={!history.current || history.saving || busy}
      onClick={async () => {
        if (!history.current) return;
        await history.pin(history.current.id);
        onCompare();
      }}
    >
      {history.saving
        ? 'Saving…'
        : history.current && history.a?.id === history.current.id
          ? 'Baseline pinned'
          : 'Set as baseline'}
    </button>
  );
}
