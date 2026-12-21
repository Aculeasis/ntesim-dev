import { useState } from 'react';
import { Icon } from '../../components/ui/Artwork';
import { Dialog } from '../../components/ui/Dialog';
import { SourceView } from '../../components/ui/SourceView';
import { format } from '../../components/ui/format';
import type { RotationWarning, RotationWarningKind } from '../../domain/contracts/report';
import type { SourceExecution } from '../../domain/contracts/source';
import type { SourceLocation } from '../../domain/contracts/script';
import { firstExecution, type TrialResult } from '../../domain/contracts/trials';
import { display } from '../../domain/localization';
import { msg, plural, tr } from '../../domain/locale';

const titles: Record<RotationWarningKind, string> = {
  skill_cooldown: msg('Skill cooldown'),
  ultimate_cooldown: msg('Ultimate cooldown'),
  swap_cooldown: msg('Swap cooldown'),
  dodge_cooldown: msg('Dodge cooldown'),
  insufficient_energy: msg('Insufficient energy'),
  insufficient_stamina: msg('Insufficient stamina'),
  insufficient_resources: msg('Insufficient resources'),
  skill_unavailable: msg('Skill unavailable'),
  swap_restricted: msg('Swap restricted'),
  redundant_swap: msg('Redundant swap'),
  input_recovery: msg('Input recovery'),
};

function seconds(us: number) {
  return us > 0 && us < 1000 ? tr('<0.001s') : tr('{0}s', format(us / 1e6, 3));
}

export function RunWarnings({
  result,
  failed,
  draft,
  onReveal,
}: {
  result: TrialResult | null;
  failed?: SourceExecution;
  draft?: string;
  onReveal?: (location: SourceLocation) => void;
}) {
  const [expanded, setExpanded] = useState(false);
  const [selection, setSelection] = useState<SourceLocation>();
  const execution = result ? firstExecution(result) : failed;
  const summaries = result?.aggregate.rotation_warnings ?? [];
  const failures = failed?.report.rotation_warnings ?? [];
  const warnings = [...new Set([...summaries, ...failures].map((row) => row.category))];
  if (!draft && !warnings.length) return null;
  const completed = result?.aggregate.completed ?? 1;
  const actors = summaries.flatMap((w) => w.actors);
  const wait = actors.reduce((sum, a) => sum + Number(a.wait_us), 0);
  const skips = actors.reduce((sum, a) => sum + Number(a.skipped), 0);
  function reveal(line: number) {
    if (!execution) return;
    const source = execution.source;
    let offset = 0;
    for (let i = 1; i < line; i++) {
      const end = source.indexOf('\n', offset);
      if (end < 0) return;
      offset = end + 1;
    }
    const end = source.indexOf('\n', offset);
    const location = { line, column: 1, offset, length: (end < 0 ? source.length : end) - offset };
    if (onReveal) onReveal(location);
    else setSelection(location);
  }
  function actorRows(warning: RotationWarning, source: SourceExecution, isFailure: boolean) {
    return warning.actors.map((actor) => (
      <div className="warning-actor" key={actor.actor_index}>
        <span>{display.actor(actor.actor_index, source.report.final_actor_states)}</span>
        <div>
          {[
            actor.wait_us > 0 &&
              tr(
                isFailure ? msg('Waited {0}') : msg('Waited {0} on average'),
                seconds(Number(actor.wait_us) / actor.affected_trials),
              ),
            actor.skipped > 0 &&
              (actor.skipped === 1
                ? tr('Skipped once')
                : tr('Skipped {0} times', format(actor.skipped))),
            !isFailure &&
              warning.actors.length > 1 &&
              tr('{0} iterations', format(actor.affected_trials)),
          ]
            .filter(Boolean)
            .join(' · ')}
          {actor.example && <small>{tr('First block · {0}', actor.example)}</small>}
        </div>
        <div className="warning-lines">
          {actor.lines.map((line) => (
            <button
              key={line}
              type="button"
              onClick={() => reveal(line)}
              title={onReveal ? tr('Show in editor') : tr('Show executed source')}
            >
              L{line}
            </button>
          ))}
          {actor.more_lines && '…'}
        </div>
      </div>
    ));
  }
  return (
    <div className="run-warnings">
      <div className="warning-bar">
        <Icon name="warning" />
        {warnings.length > 0 ? (
          <button
            type="button"
            aria-expanded={expanded}
            aria-controls="rotation-warnings"
            onClick={() => setExpanded(!expanded)}
          >
            <span className="warning-text">
              <strong>
                {format(warnings.length)}{' '}
                {plural(warnings.length, 'rotation warning', 'rotation warnings')}
              </strong>
              {draft && <span role="status">{draft}</span>}
            </span>
            <Icon name="chevrons" />
          </button>
        ) : (
          <span role="status">{draft}</span>
        )}
      </div>
      {execution && warnings.length > 0 && (
        <div id="rotation-warnings" hidden={!expanded}>
          {expanded && (
            <>
              {summaries.length > 0 && (
                <div className="warning-summary">
                  {tr(
                    'Average per iteration · {0} waiting · {1} skipped actions',
                    seconds(wait / completed),
                    skips > 0 && skips / completed < 0.001
                      ? '<0.001'
                      : format(skips / completed, 3),
                  )}
                </div>
              )}
              {warnings.map((category) => {
                const summary = summaries.find((row) => row.category === category);
                const failure = failures.find((row) => row.category === category);
                return (
                  <section key={category}>
                    <header>
                      <strong>{tr(titles[category])}</strong>
                      {summary && (
                        <span>
                          {format(summary.affected_trials)} / {format(completed)} ·{' '}
                          {format((100 * summary.affected_trials) / completed, 2)}%
                        </span>
                      )}
                    </header>
                    {summary && actorRows(summary, execution, false)}
                    {failure && failed && (
                      <>
                        <small>{tr('Failed iteration · Seed {0}', failed.report.seed)}</small>
                        {actorRows(failure, failed, true)}
                      </>
                    )}
                  </section>
                );
              })}
            </>
          )}
        </div>
      )}
      {selection && execution && (
        <Dialog
          id="warning-source"
          title={tr('Executed source')}
          onClose={() => setSelection(undefined)}
        >
          <SourceView execution={execution} event={null} selection={selection} />
        </Dialog>
      )}
    </div>
  );
}
