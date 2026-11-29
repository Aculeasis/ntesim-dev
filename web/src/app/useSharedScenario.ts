import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import { errorMessage } from '../components/ui/format';
import type { ConfigState } from '../features/editor/useConfig';
import { openScriptPayload } from '../features/import-export/script-share';
import { readShareLink } from '../features/import-export/share-url';

const busyMessage = 'Finish or stop the current execution, then open the share link again.';

export function useSharedScenario(config: ConfigState, busy: boolean, onOpen: () => void) {
  const [error, setError] = useState('');
  const latest = useRef({ config, busy, onOpen });
  useLayoutEffect(() => {
    latest.current = { config, busy, onOpen };
  });

  useEffect(() => {
    let pending: AbortController | undefined;
    const open = async () => {
      pending?.abort();
      pending = new AbortController();
      const { signal } = pending;
      const href = window.location.href;
      const draft = latest.current.config.draft;
      const isCurrent = () =>
        !signal.aborted && href === window.location.href && draft === latest.current.config.draft;
      setError('');
      try {
        const share = readShareLink(href);
        if (!share) {
          if (!window.location.hash) latest.current.config.leaveSharedDraft();
          return;
        }
        if (latest.current.busy) {
          setError(busyMessage);
          return;
        }
        const source =
          share.kind === 'team' ? share.source : await openScriptPayload(share.payload, signal);
        if (!isCurrent()) return;
        if (latest.current.busy) {
          setError(busyMessage);
          return;
        }
        latest.current.config.openSharedDraft(source, share.kind === 'team' ? share.id : undefined);
        latest.current.onOpen();
      } catch (error) {
        if (isCurrent()) setError(errorMessage(error));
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
    setError('');
  };

  return { error, clear };
}
