import { Icon } from '../../components/ui/Artwork';
import { errorMessage } from '../../components/ui/format';
import { locale, msg, tr } from '../../domain/locale';
import { useEffect, useRef, useState } from 'react';
import type { SimulationState } from '../simulation/useSimulation';
import {
  downloadFile,
  generateReportFilename,
  serializeReportBundle,
} from '../../infrastructure/storage/files';
import { reportCodec } from '../../infrastructure/storage/report-codec';
import { attachPngReport } from '../../infrastructure/storage/report-png';
import { captureResults } from './report-capture';

type ReportFormat = 'json' | 'nter' | 'png';

// Preparing a download can outlive the menu that started it.
export function useReportExport(
  run: SimulationState,
  busy: boolean,
  onPreparing: (message: string) => () => void,
  onError: (message: () => string) => void,
) {
  const [preparing, setPreparing] = useState<ReportFormat | null>(null);
  const pending = useRef<AbortController | null>(null);
  const current = useRef({ runId: run.runId, result: run.result, busy });
  current.current = { runId: run.runId, result: run.result, busy };
  useEffect(() => () => pending.current?.abort(), []);
  const exportAs = async (format: ReportFormat) => {
    if (pending.current || !run.result || (format === 'png' && busy)) return;
    setPreparing(format);
    const clearPending = onPreparing(msg('Preparing report…'));
    const controller = new AbortController();
    controller.signal.addEventListener('abort', clearPending, { once: true });
    pending.current = controller;
    const identity = current.current;
    const imageLanguage = locale;
    const stable = () =>
      !controller.signal.aborted &&
      locale === imageLanguage &&
      current.current.runId === identity.runId &&
      current.current.result === identity.result &&
      !current.current.busy;
    try {
      const text = serializeReportBundle(run, format !== 'json');
      if (format === 'json') downloadFile(generateReportFilename(format), text);
      else {
        let image: Blob | undefined;
        if (format === 'png') {
          const region = document.getElementById('report-capture');
          if (!region) throw new Error(msg('Results image is unavailable.'));
          image = await captureResults(region, stable);
        }
        const container = await reportCodec(
          'encode',
          new TextEncoder().encode(text),
          controller.signal,
        );
        if (format === 'nter')
          downloadFile(generateReportFilename(format), container, 'application/octet-stream');
        else {
          const output = attachPngReport(new Uint8Array(await image!.arrayBuffer()), container);
          if (!stable())
            throw new Error(msg('Results changed while saving the report. Try again.'));
          downloadFile(generateReportFilename(format), output, 'image/png');
        }
      }
    } catch (error) {
      if (!controller.signal.aborted)
        onError(() =>
          tr('Could not save the {0} report. {1}', format.toUpperCase(), tr(errorMessage(error))),
        );
    } finally {
      clearPending();
      pending.current = null;
      setPreparing(null);
    }
  };
  return { available: !!run.result, busy, preparing, exportAs };
}

export function ReportExport({
  report,
  onClose,
}: {
  report: ReturnType<typeof useReportExport>;
  onClose: () => void;
}) {
  const { available, busy, preparing } = report;
  const [open, setOpen] = useState(false);
  const opener = useRef<HTMLButtonElement>(null);
  const menu = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!open) return;
    menu.current?.querySelector('button')?.focus({ preventScroll: true });
    menu.current?.scrollIntoView({ block: 'nearest' });
  }, [open]);
  const save = (format: ReportFormat) => {
    onClose();
    void report.exportAs(format);
  };
  return (
    <>
      <button
        id="export-report-btn"
        role="menuitem"
        ref={opener}
        disabled={!available || !!preparing}
        title={!available ? tr('Run a simulation before saving a report.') : undefined}
        aria-haspopup="menu"
        aria-expanded={open}
        aria-controls="report-export-menu"
        onClick={() => setOpen(!open)}
        onKeyDown={(event) => {
          if (['ArrowDown', 'ArrowUp', 'ArrowRight'].includes(event.key)) {
            event.preventDefault();
            setOpen(true);
          }
        }}
      >
        <Icon name="download" />
        {tr('Save report')}{' '}
        <span className="dropdown-caret" aria-hidden="true">
          {open ? '▴' : '▾'}
        </span>
      </button>
      {open && (
        <div
          id="report-export-menu"
          aria-labelledby="export-report-btn"
          role="menu"
          ref={menu}
          onKeyDown={(event) => {
            const items = Array.from(
              menu.current!.querySelectorAll<HTMLButtonElement>('button:not(:disabled)'),
            );
            const index = items.indexOf(document.activeElement as HTMLButtonElement);
            if (['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(event.key)) {
              event.preventDefault();
              items[
                event.key === 'Home'
                  ? 0
                  : event.key === 'End'
                    ? items.length - 1
                    : (index + (event.key === 'ArrowDown' ? 1 : items.length - 1)) % items.length
              ]?.focus();
            } else if (event.key === 'Escape' || event.key === 'ArrowLeft') {
              event.preventDefault();
              event.stopPropagation();
              setOpen(false);
              opener.current?.focus();
            } else if (event.key === 'Tab') setOpen(false);
          }}
        >
          <button id="export-report-json" role="menuitem" onClick={() => save('json')}>
            JSON
          </button>
          <button id="export-report-nter" role="menuitem" onClick={() => save('nter')}>
            {tr('Compressed report')}
          </button>
          <button
            id="export-report-png"
            role="menuitem"
            disabled={busy}
            aria-describedby={busy ? 'report-png-reason' : undefined}
            onClick={() => save('png')}
          >
            {tr('PNG with report')}
          </button>
          {busy && (
            <p id="report-png-reason">
              {tr('PNG is available when simulation and sample execution finish or stop.')}
            </p>
          )}
        </div>
      )}
    </>
  );
}
