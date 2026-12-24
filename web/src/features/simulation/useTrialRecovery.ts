import { useEffect, useState } from 'react';
import { errorMessage } from '../../components/ui/format';
import type { CompiledSourceProgram, ScriptDiagnostic } from '../../domain/contracts/script';
import type { SourceExecution } from '../../domain/contracts/source';
import { tr } from '../../domain/locale';
import type { SimulationState } from './useSimulation';

// Only remove a whole, standalone duplicate. Leave comments, lists, branches and
// other rejected actions to the author, even when the diagnostic sounds similar.
export function duplicateSwap(e: SourceExecution) {
  const { diagnostic, report, request, source, occurrences, failure_context } = e;
  const rejected = report.rejected_action;
  if (
    !rejected ||
    diagnostic?.code !== 'admission' ||
    rejected.reason.kind !== 'other' ||
    rejected.reason.message !== 'This character is already active.' ||
    failure_context?.command_index !== rejected.command_index
  )
    return;
  const action = request.actions[rejected.command_index];
  const previous = occurrences[failure_context.occurrence_index - 1];
  const { line, offset } = diagnostic.loc;
  if (
    action?.kind !== 'switch_actor' ||
    action.target_actor_index !== rejected.actor_index ||
    !previous ||
    previous.completed_us == null ||
    previous.loc?.line !== line - 1 ||
    previous.kind !== 'action'
  )
    return;
  const first = request.actions[previous.command_indices?.[0]];
  if (first?.kind !== 'switch_actor' || first.target_actor_index !== action.target_actor_index)
    return;
  const start = source.lastIndexOf('\n', offset) + 1;
  const next = source.indexOf('\n', offset);
  const statement = source.slice(start, next < 0 ? undefined : next).trim();
  const prior = source.slice(source.lastIndexOf('\n', start - 2) + 1, start).trim();
  if (
    statement !== prior ||
    !/^[a-zA-Z_]\w*[ \t]+swap[ \t]*;$/.test(statement) ||
    source.slice(offset, offset + 4) !== 'swap'
  )
    return;
  return {
    source: source.slice(0, start) + source.slice(next < 0 ? source.length : next + 1),
    actor: request.actors.find((a) => a.slot === rejected.actor_index)?.character_id,
  };
}

type Check = { runId: number; source: string; execution?: SourceExecution; error?: string };

export function useTrialRecovery(
  run: SimulationState,
  draft: {
    source: string;
    diagnostics: ScriptDiagnostic[];
    compiled: CompiledSourceProgram | null;
    setSource: (source: string) => void;
    compile: (source: string) => CompiledSourceProgram | null;
  },
  onBusy: (busy: boolean) => void,
  editing: boolean,
) {
  const [check, setCheck] = useState<Check>();
  const [closed, setClosed] = useState<SourceExecution | ScriptDiagnostic>();
  const [jump, setJump] = useState(0);
  const [inspected, inspect] = useState<ScriptDiagnostic>();
  const compilerIssue = inspected && draft.diagnostics.includes(inspected) ? inspected : undefined;
  useEffect(() => {
    setCheck(undefined);
    setClosed(undefined);
    inspect(undefined);
  }, [run.runId]);
  const original = run.failedTrial?.execution;
  const current =
    editing && check?.runId === run.runId && check.source === draft.source ? check : undefined;
  const sample = current?.execution;
  const passed = !!(
    sample?.report.success &&
    sample.report.execution_completed &&
    !sample.diagnostic
  );
  const execution = sample ?? (original?.source === draft.source ? original : undefined);
  const diagnostic = draft.compiled ? (execution?.diagnostic ?? undefined) : undefined;
  const patch = execution && diagnostic ? duplicateSwap(execution) : undefined;
  const checking = !!current && !sample && !current.error;
  const retry = async (repair = false) => {
    if (!original || !draft.compiled || (repair && !patch)) return;
    const source = repair && patch ? patch.source : draft.source;
    const test = { source, runId: run.runId };
    let testedSource = draft.source;
    onBusy(true);
    setCheck(test);
    try {
      const compiled = repair ? draft.compile(source) : draft.compiled;
      if (!compiled)
        throw new Error(tr('The suggested edit did not compile. Your draft is unchanged.'));
      if (repair) draft.setSource(source);
      testedSource = source;
      const execution = await run
        .controller()
        .execute('SOURCE_SAMPLE', { compiled, seed: original.report.seed });
      setCheck({ ...test, execution });
    } catch (error) {
      setCheck({ ...test, source: testedSource, error: errorMessage(error) });
    } finally {
      onBusy(false);
    }
  };
  return {
    compilerIssue,
    execution,
    diagnostic,
    patch,
    checking,
    editing,
    passed,
    retry,
    check: current,
    open: compilerIssue ? compilerIssue !== closed : !!diagnostic && execution !== closed,
    dismiss: () => {
      setClosed(compilerIssue ?? execution);
    },
    jump,
    show: (issue?: ScriptDiagnostic) => {
      inspect(issue);
      setClosed(undefined);
      setJump((j) => j + 1);
    },
  };
}
export type TrialRecovery = ReturnType<typeof useTrialRecovery>;
