import { useCallback, useEffect, useRef, useState } from 'react';
import type { DamageInterval } from '../domain/replay/events';
import type { View } from './Tabs';
import type { StudioDialog } from './StudioDialogs';

export function useWorkspaceView(
  available: boolean,
  runId: number,
  canStart: boolean,
  run: () => void,
) {
  const actionsHeader = useRef<HTMLDivElement>(null);
  const [view, setView] = useState<View>('config'),
    [replay, setReplay] = useState<{ runId: number; interval?: DamageInterval }>(),
    [dialog, setDialog] = useState<StudioDialog>(null),
    [toolsPlacement, setToolsPlacement] = useState<'bottom' | 'top'>('bottom'),
    [sampling, setSampling] = useState(false),
    [floatingActions, setFloatingActions] = useState(false);
  const start = useCallback(() => {
    if (!canStart || sampling) return;
    setView('config');
    run();
  }, [canStart, sampling, run]);
  const show = useCallback(
    (view: View, interval?: DamageInterval) => {
      // Defer building the replay until first use. Keep it mounted for the
      // rest of this run so tab changes preserve the selected seed and cursor.
      if (view === 'sample') setReplay({ runId, interval });
      setView(view);
      setFloatingActions(false);
      window.scrollTo({ top: 0, behavior: 'instant' });
    },
    [runId],
  );
  useEffect(() => {
    if (available) show('results');
  }, [available, runId, show]);
  useEffect(() => {
    const handle = (e: KeyboardEvent) => {
      if (dialog || document.querySelector('dialog:modal')) return;
      if ((e.ctrlKey || e.metaKey) && e.key === 'Enter') {
        e.preventDefault();
        start();
      }
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        setView('config');
        setDialog({ kind: 'search', category: 'actions' });
      }
    };
    document.addEventListener('keydown', handle);
    return () => document.removeEventListener('keydown', handle);
  }, [start, dialog]);
  useEffect(() => {
    // Keep the actions in the header until it scrolls away, then float them.
    const header = actionsHeader.current;
    if (!header || view !== 'config') {
      setFloatingActions(false);
      return;
    }
    const observer = new IntersectionObserver(([entry]) =>
      setFloatingActions(!entry.isIntersecting),
    );
    observer.observe(header);
    return () => observer.disconnect();
  }, [view]);

  return {
    start,
    actionsHeader,
    view,
    setView,
    show,
    replay: replay?.runId === runId ? replay : undefined,
    dialog,
    setDialog,
    toolsPlacement,
    setToolsPlacement,
    sampling,
    setSampling,
    floatingActions,
  };
}
