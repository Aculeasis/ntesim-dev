import type { ConfigState } from './useConfig';
import type { ScriptDiagnostic } from '../../domain/contracts/script';
import { useMemo } from 'react';
import { Icon } from '../../components/ui/Artwork';
import {
  diagnosticLabel,
  diagnosticLocation,
  diagnosticMessage,
} from '../../components/ui/diagnostic';
import { tr } from '../../domain/locale';
import { display } from '../../domain/localization';
import type { TrialRecovery } from '../simulation/useTrialRecovery';

// Suggest one adjacent transposition only when the native compiler accepts
// the entire script. Never guess which of several valid actions was meant.
export function actionCorrection(
  source: string,
  d: ScriptDiagnostic,
  compile: ConfigState['compile'],
) {
  const { offset, length } = d.loc;
  const word = source.slice(offset, offset + length);
  if (
    d.code !== 'configuration' ||
    !/^[a-z]{3,12}$/.test(word) ||
    !d.message.startsWith('Unsupported ' + word + ' model for ')
  )
    return;
  let proposal;
  for (let i = 1; i < length; i++) {
    if (word[i] === word[i - 1]) continue;
    const action = word.slice(0, i - 1) + word[i] + word[i - 1] + word.slice(i + 1);
    const candidate = source.slice(0, offset) + action + source.slice(offset + length);
    try {
      if (!compile(candidate)) continue;
    } catch {
      return;
    }
    if (proposal) return;
    proposal = { action, source: candidate };
  }
  return proposal;
}

export function TrialDiagnostic({
  recovery,
  config,
  diagnostic,
  busy,
  onEdit,
}: {
  recovery: TrialRecovery;
  config: ConfigState;
  diagnostic: ScriptDiagnostic;
  busy: boolean;
  onEdit: () => void;
}) {
  const { execution, compilerIssue, patch, retry } = recovery;
  const { source, compile } = config;
  const correction = useMemo(
    () => compilerIssue && actionCorrection(source, compilerIssue, compile),
    [source, compilerIssue, compile],
  );
  const report = compilerIssue ? undefined : execution?.report;
  const { loc } = diagnostic;
  return (
    <section
      className="trial-diagnostic"
      id="trial-diagnostic"
      data-diagnostic-code={diagnostic.code}
      aria-label={compilerIssue ? tr('Configuration needs attention') : tr('Trial stopped')}
    >
      <Icon name="error" />
      <div>
        <strong role="alert">{diagnosticMessage(diagnostic.message)}</strong>
        {patch && (
          <p>
            {tr(
              'Line {0} already switched to {1}. Remove the second swap on line {2}.',
              loc.line - 1,
              display.character(patch.actor),
              loc.line,
            )}
          </p>
        )}
        <div className="trial-facts">
          <span>{diagnosticLocation(diagnostic)}</span>
          <span>{diagnosticLabel(diagnostic)}</span>
          {report && (
            <>
              <span>
                {tr('Seed')} {report.seed}
              </span>
              <span>{tr('excluded from statistics')}</span>
            </>
          )}
        </div>
        <div className="trial-tools">
          {correction && (
            <button
              className="run-button"
              disabled={busy}
              onClick={() => config.setSource(correction.source)}
            >
              {tr('Change to “{0}”', correction.action)}
            </button>
          )}
          {patch && (
            <button className="run-button" disabled={busy} onClick={() => void retry(true)}>
              <Icon name="play" />
              {tr('Remove duplicate & retry')}
            </button>
          )}
          <button onClick={onEdit}>
            <Icon name="pencil" />
            {tr('Edit line')}
          </button>
        </div>
      </div>
      <button className="text-button" onClick={recovery.dismiss} aria-label={tr('Close')}>
        <Icon name="close" />
      </button>
    </section>
  );
}
