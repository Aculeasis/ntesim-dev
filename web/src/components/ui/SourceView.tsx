import { tr } from '../../domain/locale';
import { useEffect, useRef } from 'react';
import type { SourceExecution } from '../../domain/contracts/source';
import type { ReplayEvent } from '../../domain/replay/events';
import { eventLocation } from '../../domain/replay/source';
import { textareaRange } from './textareaRange';

export function SourceView({
  execution,
  event,
  selection,
}: {
  selection?: import('../../domain/contracts/script').SourceLocation;
  execution: SourceExecution;
  event: ReplayEvent | null;
}) {
  const area = useRef<HTMLTextAreaElement>(null);
  const location = selection ?? eventLocation(execution, event) ?? execution.diagnostic?.loc;
  useEffect(() => {
    const el = area.current;
    if (!el || !location) return;
    if (event) el.focus({ preventScroll: true });
    el.setSelectionRange(...textareaRange(execution.source, location));
    el.scrollTop = Math.max(0, (location.line - 4) * 20);
  }, [execution, event, location]);
  return (
    <>
      {location && (
        <p className="chart-note">
          {tr('Line') + ' '}
          {location.line}
          {tr(', column') + ' '}
          {location.column}
        </p>
      )}
      <textarea
        className="executed-source"
        ref={area}
        aria-label={tr('Executed source')}
        value={execution.source}
        readOnly
        wrap="off"
        spellCheck={false}
        rows={14}
      />
    </>
  );
}
