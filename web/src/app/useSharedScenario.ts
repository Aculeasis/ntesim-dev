import { msg, tr } from '../domain/locale';
import { useEffect, useLayoutEffect, useRef } from 'react';
import { errorMessage } from '../components/ui/format';
import type { ConfigState } from '../features/editor/useConfig';
import { openScriptPayload } from '../features/import-export/script-share';
import { readShareLink } from '../features/import-export/share-url';

const busyMessage = msg('Finish or stop the current execution, then open the share link again.');

export function useSharedScenario(
  config: ConfigState,
  busy: boolean,
  onOpen: () => void,
  onError: (message: string) => void,
  onClear?: () => void,
) {
  const latest = useRef({ config, busy, onOpen, onError, onClear });
  useLayoutEffect(() => {
    latest.current = { config, busy, onOpen, onError, onClear };
  });

  useEffect(() => {
    let pending: AbortController | undefined;
    const open = async () => {
      pending?.abort();
      pending = new AbortController();
      const { signal } = pending;
      const href = window.location.href;
      const revision = latest.current.config.draftRevision;
      const isCurrent = () =>
        !signal.aborted &&
        href === window.location.href &&
        revision === latest.current.config.draftRevision;
      try {
        const share = readShareLink(href);
        if (!share) {
          if (!window.location.hash) {
            latest.current.config.leaveSharedDraft();
            latest.current.onClear?.();
          }
          return;
        }
        if (latest.current.busy) {
          latest.current.onError(tr(busyMessage));
          return;
        }
        const source =
          share.kind === 'team' ? share.source : await openScriptPayload(share.payload, signal);
        if (!isCurrent()) return;
        if (latest.current.busy) {
          latest.current.onError(tr(busyMessage));
          return;
        }
        latest.current.config.openSharedDraft(source, share.kind === 'team' ? share.id : undefined);
        latest.current.onOpen();
      } catch (error) {
        if (isCurrent())
          latest.current.onError(
            tr(
              '{0} Check that you copied the whole link or ask for the .nte file.',
              tr(errorMessage(error)),
            ),
          );
      }
    };
    const navigate = () => void open();
    navigate();
    window.addEventListener('hashchange', navigate);
    return () => {
      pending?.abort();
      window.removeEventListener('hashchange', navigate);
    };
  }, []);

  const clear = () => {
    const url = new URL(window.location.href);
    if (url.hash.startsWith('#t/') || url.hash.startsWith('#s/')) {
      url.hash = '';
      window.history.replaceState(window.history.state, '', url);
    }
    latest.current.onClear?.();
  };

  return { clear };
}
