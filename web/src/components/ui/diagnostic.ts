import type { ScriptDiagnostic } from '../../domain/contracts/script';
import { errorMessage } from './format';
import { msg, tr } from '../../domain/locale';

const categories: Record<ScriptDiagnostic['code'], string> = {
  lexical: msg('Invalid token'),
  syntax: msg('Syntax error'),
  binding: msg('Invalid name'),
  configuration: msg('Invalid configuration'),
  evaluation: msg('Expression error'),
  arithmetic: msg('Calculation error'),
  work_limit: msg('Script step limit'),
  action_limit: msg('Action limit'),
  event_limit: msg('Event limit'),
  admission: msg('Action rejected'),
  horizon: msg('Simulation time limit'),
  energy_gate: msg('Energy wait timed out'),
  rotation_ended: msg('Rotation ended early'),
};

export function diagnosticLabel({ code }: ScriptDiagnostic) {
  return Object.hasOwn(categories, code) ? tr(categories[code]) : tr('Script error');
}

export function diagnosticLocation({ loc }: ScriptDiagnostic) {
  return tr('Line {0}, column {1}', loc.line, loc.column);
}

export function diagnosticMessage(value: string | null | undefined) {
  // Remove only redundant halt tags. Keep native details and all unknown messages intact.
  return errorMessage(value).replace(
    /^(?:LIVE_ENERGY_WAIT_PENDING|VICTORY_NOT_REACHED|ABSOLUTE_TIME_LIMIT|SOURCE_HORIZON_PENDING): (?=\S)/,
    '',
  );
}
