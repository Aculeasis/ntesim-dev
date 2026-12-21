import { msg, tr } from '../../domain/locale';
import { useCallback, useEffect, useRef, useState } from 'react';
import { errorMessage } from '../../components/ui/format';

export type CopyFeedback = {
  message: string | (() => string);
  tone: 'pending' | 'success' | 'error';
  link?: string;
};

export async function copyShareLink(
  link: string | Promise<string>,
  clipboard = navigator.clipboard,
) {
  let copied = false;
  if (typeof link !== 'string' && clipboard?.write && typeof ClipboardItem !== 'undefined') {
    const text = link.then((url) => new Blob([url], { type: 'text/plain' }));
    void text.catch(() => {});
    try {
      await clipboard.write([new ClipboardItem({ 'text/plain': text })]);
      copied = true;
    } catch {
      // A completed URL can still be copied manually.
    }
  } else {
    const url = typeof link === 'string' ? link : await link;
    try {
      if (clipboard?.writeText) {
        await clipboard.writeText(url);
        copied = true;
      }
    } catch {
      // A completed URL can still be copied manually.
    }
  }
  const url = await link;
  return copied ? null : url;
}

export function useShareCopy() {
  const [feedback, setFeedback] = useState<CopyFeedback | null>(null);
  const attempt = useRef(0);
  useEffect(() => {
    if (feedback?.tone !== 'success') return;
    const timer = window.setTimeout(() => setFeedback(null), 4_000);
    return () => window.clearTimeout(timer);
  }, [feedback]);

  const copy = useCallback(async (link: string | Promise<string>) => {
    const current = ++attempt.current;
    setFeedback(
      typeof link === 'string' ? null : { message: msg('Preparing script link…'), tone: 'pending' },
    );
    try {
      const manual = await copyShareLink(link);
      if (current !== attempt.current) return;
      setFeedback(
        manual
          ? {
              message: msg('Clipboard unavailable. Select and copy the link below.'),
              tone: 'error',
              link: manual,
            }
          : { message: msg('Link copied'), tone: 'success' },
      );
    } catch (error) {
      if (current === attempt.current) setFeedback({ message: errorMessage(error), tone: 'error' });
    }
  }, []);

  const showPending = useCallback((message: string) => {
    const current = ++attempt.current;
    setFeedback({ message, tone: 'pending' });
    return () => {
      if (current === attempt.current) setFeedback(null);
    };
  }, []);

  const showError = useCallback((message: () => string) => {
    ++attempt.current;
    setFeedback({ message, tone: 'error' });
  }, []);

  const dismiss = useCallback(() => {
    ++attempt.current;
    setFeedback(null);
  }, []);

  return { feedback, copy, showPending, showError, dismiss };
}

export function ShareLinkNotice({
  feedback,
  onDismiss,
}: {
  feedback: CopyFeedback | null;
  onDismiss: () => void;
}) {
  return (
    <div className="share-link-notice" data-tone={feedback?.tone}>
      {feedback && (
        <span className="share-link-notice-icon" aria-hidden="true">
          {feedback.tone === 'success' ? '✓' : feedback.tone === 'error' ? '!' : '…'}
        </span>
      )}
      <p role={feedback?.tone === 'error' ? 'alert' : 'status'}>
        {feedback &&
          (typeof feedback.message === 'string' ? tr(feedback.message) : feedback.message())}
      </p>
      {feedback?.tone === 'error' && (
        <button type="button" onClick={onDismiss} aria-label={tr('Dismiss notification')}>
          ×
        </button>
      )}
      {feedback?.link && (
        <input
          type="text"
          aria-label={tr('Share link')}
          value={feedback.link}
          readOnly
          onFocus={(event) => event.currentTarget.select()}
        />
      )}
    </div>
  );
}
