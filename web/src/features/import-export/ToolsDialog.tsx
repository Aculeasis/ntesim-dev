import { Icon } from '../../components/ui/Artwork';
import { msg, tr } from '../../domain/locale';
import { useEffect, useRef, useState, type RefObject } from 'react';
import {
  importFile,
  importReportFile,
  type ImportedReportBundle,
} from '../../infrastructure/storage/files';
import type { ScriptLinkMode } from '../../infrastructure/storage/script-payload';
import { errorMessage } from '../../components/ui/format';
import { ReportExport, type useReportExport } from './ReportExport';

export function ToolsDialog({
  onImportScript,
  onImport,
  onImportReport,
  report,
  onExport,
  linkMode,
  onLinkMode,
  onCopyScript,
  onError,
  onClose,
  onPlacementChange,
}: {
  onImportScript?: (source: string) => void;
  onImport?: (source: string) => void;
  onImportReport?: (report: ImportedReportBundle) => void;
  report: ReturnType<typeof useReportExport>;
  onExport: () => void;
  linkMode: ScriptLinkMode;
  onLinkMode: (mode: ScriptLinkMode) => void;
  onCopyScript: () => void;
  onError?: (message: () => string) => void;
  onClose: () => void;
  onPlacementChange?: (placement: 'bottom' | 'top') => void;
}) {
  const container = useRef<HTMLDivElement>(null),
    scriptInput = useRef<HTMLInputElement>(null),
    reportInput = useRef<HTMLInputElement>(null),
    [placement, setPlacement] = useState<'bottom' | 'top'>('bottom');

  const hints = {
    short: tr('Auto-format and omit comments and the title'),
    full: tr('Keep the exact script, including comments'),
  };
  const importScriptHandler = onImportScript ?? onImport;
  const selection = useRef(0);

  useEffect(() => {
    const update = () => {
      const el = container.current;
      if (!el) return;
      const parent = el.parentElement;
      const rect = (parent ?? el).getBoundingClientRect();
      const height = el.scrollHeight;
      const spaceBelow = window.innerHeight - rect.bottom;
      const spaceAbove = rect.top;
      const next = spaceBelow < height + 8 && spaceAbove > spaceBelow ? 'top' : 'bottom';
      el.style.maxHeight = Math.max(0, (next === 'top' ? spaceAbove : spaceBelow) - 8) + 'px';
      const centered = rect.left + (rect.width - el.offsetWidth) / 2;
      const left = Math.max(8, Math.min(centered, window.innerWidth - el.offsetWidth - 8));
      el.style.left = left - rect.left + 'px';
      setPlacement(next);
      onPlacementChange?.(next);
    };
    update();
    const observer = new ResizeObserver(update);
    observer.observe(container.current!);
    window.addEventListener('resize', update);
    window.addEventListener('scroll', update, true);
    return () => {
      observer.disconnect();
      window.removeEventListener('resize', update);
      window.removeEventListener('scroll', update, true);
    };
  }, [onPlacementChange]);

  useEffect(() => {
    const onPointer = (e: MouseEvent) => {
      if (container.current && !container.current.parentElement?.contains(e.target as Node)) {
        onClose();
      }
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    document.addEventListener('pointerdown', onPointer);
    document.addEventListener('keydown', onKey);
    return () => {
      document.removeEventListener('pointerdown', onPointer);
      document.removeEventListener('keydown', onKey);
    };
  }, [onClose]);

  const runImport = async <T,>(
    file: File | undefined,
    input: RefObject<HTMLInputElement | null>,
    read: (file: File) => Promise<T>,
    accept: ((value: T) => void) | undefined,
  ) => {
    const element = input.current;
    if (!file || !element || element.disabled || !accept) return;
    // A new selection, navigation or a replaced menu supersedes a pending read.
    const id = ++selection.current;
    const href = window.location.href;
    const current = () =>
      id === selection.current && input.current === element && window.location.href === href;
    try {
      const value = await read(file);
      if (current()) accept(value);
    } catch (error) {
      if (!current()) return;
      const template =
        input === scriptInput
          ? msg('Could not load “{0}” as a script. {1}')
          : msg('Could not load “{0}” as a report. {1}');
      const name = file.name;
      const reason =
        error instanceof SyntaxError
          ? msg('Invalid JSON. Check the file contents.')
          : errorMessage(error);
      onError?.(() => tr(template, name, tr(reason)));
    } finally {
      if (current()) {
        element.value = '';
        onClose();
      }
    }
  };

  return (
    <div
      ref={container}
      id="tools-dialog"
      className="tools-dropdown"
      data-placement={placement}
      role="menu"
    >
      <button id="import-btn" role="menuitem" onClick={() => scriptInput.current?.click()}>
        <Icon name="folder" />
        {tr('Load script')}
      </button>
      <button
        id="import-report-btn"
        role="menuitem"
        disabled={report.busy}
        onClick={() => reportInput.current?.click()}
      >
        <Icon name="stats" />
        {tr('Load report')}
      </button>
      <hr />
      <button id="export-script" role="menuitem" onClick={onExport}>
        <Icon name="download" />
        {tr('Save script')}
      </button>
      <div className="script-link-row">
        <button
          id="copy-script-link"
          role="menuitem"
          title={hints[linkMode]}
          onClick={onCopyScript}
        >
          <Icon name="link" />
          {tr('Copy script link')}
        </button>
        <div className="link-mode" role="group" aria-label={tr('Script link format')}>
          {(['short', 'full'] as const).map((mode) => (
            <button
              key={mode}
              role="menuitemradio"
              aria-checked={mode === linkMode}
              title={hints[mode]}
              onClick={() => onLinkMode(mode)}
            >
              {mode === 'short' ? tr('Short') : tr('Full')}
            </button>
          ))}
        </div>
      </div>
      <ReportExport report={report} onClose={onClose} />
      <input
        ref={scriptInput}
        id="import-input"
        type="file"
        accept=".txt,.nte,.json"
        hidden
        onChange={(e) =>
          void runImport(e.target.files?.[0], scriptInput, importFile, importScriptHandler)
        }
      />
      <input
        ref={reportInput}
        id="import-report-input"
        type="file"
        disabled={report.busy}
        accept=".json,.nter,.png"
        hidden
        onChange={(e) =>
          void runImport(e.target.files?.[0], reportInput, importReportFile, onImportReport)
        }
      />
    </div>
  );
}

export const ToolsDropdown = ToolsDialog;
