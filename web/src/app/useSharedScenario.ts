import { tr } from '../domain/locale';
import { useEffect, useLayoutEffect, useRef } from 'react';
import { errorMessage } from '../components/ui/format';
import type { ConfigState } from '../features/editor/useConfig';
import { openScriptPayload } from '../features/import-export/script-share';
import { readShareLink } from '../features/import-export/share-url';

const busyMessage = () =>
  tr('Finish or stop the current execution, then open the share link again.');

export function useSharedScenario(
  config: ConfigState,
  busy: boolean,
  onOpen: () => void,
  onError: (message: () => string) => void,
  onClear?: () => void,
) {
  const latest = useRef({ config, busy, onOpen, onError, onClear });
  const opened = useRef<{ href: string; position: number } | null>(null);
  useLayoutEffect(() => {
    latest.current = { config, busy, onOpen, onError, onClear };
  });

  useEffect(() => {
    let pending: AbortController | undefined;
    let position = 0;
    const canLeave = () => {
      if (latest.current.config.canLeave()) return true;
      // Undo the traversal without replacing either the local or shared history entry.
      if (opened.current) window.history.go(opened.current.position - position);
      return false;
    };
    const open = async () => {
      pending?.abort();
      pending = new AbortController();
      const { signal } = pending;
      const href = window.location.href;
      // Returning from an in-page anchor or a cancelled navigation keeps the live draft.
      if (href === opened.current?.href) {
        opened.current.position = position;
        return;
      }
      const revision = latest.current.config.draftRevision;
      const isCurrent = () =>
        !signal.aborted &&
        href === window.location.href &&
        revision === latest.current.config.draftRevision;
      try {
        const share = readShareLink(href);
        if (!share) {
          if (!window.location.hash && canLeave()) {
            opened.current = null;
            latest.current.config.leaveSharedDraft();
            latest.current.onClear?.();
          }
          return;
        }
        if (latest.current.busy) {
          latest.current.onError(busyMessage);
          return;
        }
        const source =
          share.kind === 'team' ? share.source : await openScriptPayload(share.payload, signal);
        if (!isCurrent()) return;
        if (latest.current.busy) {
          latest.current.onError(busyMessage);
          return;
        }
        if (!canLeave()) return;
        opened.current = { href, position };
        latest.current.config.openSharedDraft(source, share.kind === 'team' ? share.id : undefined);
        latest.current.onOpen();
      } catch (error) {
        if (isCurrent())
          latest.current.onError(() =>
            tr(
              '{0} Check that you copied the whole link or ask for the .nte file.',
              tr(errorMessage(error)),
            ),
          );
      }
    };
    const navigate = () => {
      const { history } = window;
      const saved = history.state?.ntesimPosition;
      if (typeof saved === 'number') position = saved;
      else history.replaceState({ ...history.state, ntesimPosition: ++position }, '');
      void open();
    };
    navigate();
    window.addEventListener('hashchange', navigate);
    return () => {
      pending?.abort();
      window.removeEventListener('hashchange', navigate);
    };
  }, []);

  const clear = () => {
    opened.current = null;
    const url = new URL(window.location.href);
    if (url.hash.startsWith('#t/') || url.hash.startsWith('#s/')) {
      url.hash = '';
      window.history.replaceState(window.history.state, '', url);
    }
    latest.current.onClear?.();
  };

  return { clear };
}
