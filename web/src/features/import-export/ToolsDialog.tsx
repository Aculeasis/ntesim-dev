import { tr } from '../../domain/locale';
import { useEffect, useRef, useState, type RefObject } from 'react';
import {
  importFile,
  importReportFile,
  type ImportedReportBundle,
} from '../../infrastructure/storage/files';
import { errorMessage } from '../../components/ui/format';
export function ToolsDialog({
  onImportScript,
  onImport,
  onImportReport,
  onExport,
  onCopyScript,
  onParameters,
  onError,
  onClose,
  onPlacementChange,
}: {
  onImportScript?: (source: string) => void;
  onImport?: (source: string) => void;
  onImportReport?: (report: ImportedReportBundle) => void;
  onExport: () => void;
  onCopyScript: () => void;
  onParameters: () => void;
  onError?: (message: string) => void;
  onClose: () => void;
  onPlacementChange?: (placement: 'bottom' | 'top') => void;
}) {
  const container = useRef<HTMLDivElement>(null),
    scriptInput = useRef<HTMLInputElement>(null),
    reportInput = useRef<HTMLInputElement>(null),
    [placement, setPlacement] = useState<'bottom' | 'top'>('bottom');

  const importScriptHandler = onImportScript ?? onImport;

  useEffect(() => {
    const update = () => {
      const el = container.current;
      if (!el) return;
      const parent = el.parentElement;
      const rect = (parent ?? el).getBoundingClientRect();
      const height = el.offsetHeight || 220;
      const spaceBelow = window.innerHeight - rect.bottom;
      const spaceAbove = rect.top;
      const next = spaceBelow < height + 8 && spaceAbove > spaceBelow ? 'top' : 'bottom';
      setPlacement(next);
      onPlacementChange?.(next);
    };
    update();
    window.addEventListener('resize', update);
    window.addEventListener('scroll', update, true);
    return () => {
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

  const runImport = async (
    file: File | undefined,
    input: RefObject<HTMLInputElement | null>,
    load: (file: File) => Promise<void>,
  ) => {
    if (!file) return;
    try {
      await load(file);
    } catch (error) {
      const reason =
        error instanceof SyntaxError
          ? tr('Invalid JSON. Check the file contents.')
          : tr(errorMessage(error));
      onError?.(
        input === scriptInput
          ? tr('Could not load “{0}” as a script. {1}', file.name, reason)
          : tr('Could not load “{0}” as a report. {1}', file.name, reason),
      );
    } finally {
      if (input.current) input.current.value = '';
      onClose();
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
        {tr('Load script')}
      </button>
      <button id="import-report-btn" role="menuitem" onClick={() => reportInput.current?.click()}>
        {tr('Load report')}
      </button>
      <button id="export-script" role="menuitem" onClick={onExport}>
        {tr('Save script')}
      </button>
      <button id="copy-script-link" role="menuitem" onClick={onCopyScript}>
        {tr('Copy script link')}
      </button>
      <button id="expand-config" role="menuitem" onClick={onParameters}>
        {tr('Inspect compiled model')}
      </button>
      <input
        ref={scriptInput}
        id="import-input"
        type="file"
        accept=".txt,.nte,.json"
        hidden
        onChange={(e) =>
          void runImport(e.target.files?.[0], scriptInput, async (file) => {
            if (importScriptHandler) importScriptHandler(await importFile(file));
          })
        }
      />
      <input
        ref={reportInput}
        id="import-report-input"
        type="file"
        accept=".json,.nter,.png"
        hidden
        onChange={(e) =>
          void runImport(e.target.files?.[0], reportInput, async (file) => {
            if (onImportReport) onImportReport(await importReportFile(file));
          })
        }
      />
    </div>
  );
}

export const ToolsDropdown = ToolsDialog;
