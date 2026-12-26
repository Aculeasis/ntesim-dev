import { tr } from '../../domain/locale';
import {
  forwardRef,
  useImperativeHandle,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
  type CSSProperties,
  type PointerEvent,
  type ReactNode,
} from 'react';
import type { DisplayConfig } from '../../domain/contracts/display';
import type { SourceLocation, ScriptDiagnostic } from '../../domain/contracts/script';
import {
  editedTextareaSource,
  formattedRange,
  textareaRange,
} from '../../components/ui/textareaRange';
import { formatScript } from '../../domain/script-format';
import { toggleLineComments } from './comments';
import { highlightTokens } from './highlight';
export interface EditorHandle {
  reveal: (location: SourceLocation) => void;
  format: () => void;
}

export const CodeEditor = forwardRef<
  EditorHandle,
  {
    diagnostic?: ScriptDiagnostic;
    runtime?: boolean;
    inline?: { jump: number; content: ReactNode; dismiss: () => void };
    source: string;
    onChange: (source: string, replaced?: boolean) => void;
    editor: DisplayConfig['editor'];
  }
>(({ source, onChange, editor, diagnostic, inline, runtime }, handle) => {
  const pasteOverAll = useRef(false);
  const [unformattable, setUnformattable] = useState<string>();
  const input = useRef<HTMLTextAreaElement>(null),
    paint = useRef<HTMLPreElement>(null),
    [cursor, setCursor] = useState({ line: 1, column: 1 });
  const text = useMemo(() => source.replace(/\r\n?/g, '\n'), [source]);
  // Undo can restore text that no longer has a line ending to infer from,
  // for example after selecting the entire draft and deleting it.
  const priorEdit = useRef<{ before: string; after: string } | null>(null);
  const lastFormat = useRef<{
    before: string;
    after: string;
    original: [number, number];
    formatted: readonly [number, number];
    direction: HTMLTextAreaElement['selectionDirection'];
    native: boolean;
  } | null>(null);
  // Diagnostics and the last-valid-team notice can both change height above the code.
  const topBeforeEdit = useRef<number | null>(null);
  const changeSource = (area: HTMLTextAreaElement, inputType = '') => {
    const replaced = inputType === 'insertFromPaste' && pasteOverAll.current;
    const previous = priorEdit.current;
    const undo = inputType === 'historyUndo' || inputType === 'historyRedo';
    const value = area.value;
    let next = replaced ? value : editedTextareaSource(source, text, value);
    if (undo && previous?.after === source && previous.before.replace(/\r\n?/g, '\n') === value) {
      next = previous.before;
    }
    const edit = lastFormat.current;
    if (undo && edit) {
      if (text === edit.after && value === edit.before)
        area.setSelectionRange(...edit.original, edit.direction);
      if (text === edit.before && value === edit.after)
        area.setSelectionRange(...edit.formatted, edit.direction);
    }
    if (source !== text || next !== value) priorEdit.current = { before: source, after: next };
    topBeforeEdit.current = replaced || value === text ? null : area.getBoundingClientRect().top;
    onChange(next, replaced);
  };
  useLayoutEffect(() => {
    const area = input.current;
    const top = topBeforeEdit.current;
    topBeforeEdit.current = null;
    if (top === null || !area || document.activeElement !== area) return;
    const shift = area.getBoundingClientRect().top - top;
    if (shift) window.scrollBy({ top: shift, behavior: 'instant' });
  }, [source]);
  const panel = useRef<HTMLDivElement>(null);
  const marker = useRef<HTMLSpanElement>(null);
  // Keep the native caret aligned with the painted lines on either side of
  // the card. The mirror owns the gap only until editing starts.
  const alignPointer = (event: PointerEvent<HTMLTextAreaElement>) => {
    const box = panel.current;
    if (!box) return;
    const below = event.clientY >= box.getBoundingClientRect().bottom;
    event.currentTarget.style.paddingTop = below ? 'calc(12px + var(--trial-gap))' : '';
  };
  const inlineLine = inline && diagnostic?.loc.line;
  useLayoutEffect(() => {
    const box = panel.current,
      anchor = marker.current,
      area = input.current;
    if (!box || !anchor || !area) return;
    const shell = box.parentElement!;
    area.closest('details')?.setAttribute('open', '');
    box.focus({ preventScroll: true });
    const sync = () => {
      shell.style.setProperty('--trial-gap', box.offsetHeight + 'px');
      box.style.top = anchor.offsetTop + 'px';
    };
    sync();
    const observer = new ResizeObserver(sync);
    observer.observe(box);
    observer.observe(shell);
    const token = paint.current?.querySelector('.source-error');
    if (token && paint.current) {
      const offset = token.getBoundingClientRect().left - area.getBoundingClientRect().left;
      if (offset < 0 || offset + token.getBoundingClientRect().width > area.clientWidth) {
        area.scrollLeft += offset - area.clientWidth / 3;
        paint.current.scrollLeft = area.scrollLeft;
      }
    }
    box.scrollIntoView({ block: 'center', behavior: 'instant' });
    return () => {
      observer.disconnect();
      area.style.paddingTop = '';
    };
  }, [inlineLine, inline?.jump, diagnostic]);
  const tokens = useMemo(() => highlightTokens(text), [text]);
  const highlighted = useMemo(() => {
    const [start, end] = diagnostic ? textareaRange(source, diagnostic.loc) : [-1, -1];
    const newline = inlineLine ? text.indexOf('\n', start) : -1;
    const gap = inlineLine ? (newline < 0 ? text.length : newline) + 1 : -1;
    let cursor = 0;
    return tokens.map(({ type, text }, i) => {
      const offset = cursor;
      cursor += text.length;
      const mark = (part: string, base: number) => {
        const from = Math.max(0, start - base);
        const to = Math.min(part.length, end - base);
        const point = start === end && start >= base && start < base + part.length;
        if (!point && from >= to) return part;
        return (
          <>
            {part.slice(0, from)}
            <span className="source-error">{part.slice(from, to)}</span>
            {part.slice(to)}
          </>
        );
      };
      const content =
        gap > offset && gap <= cursor ? (
          <>
            {mark(text.slice(0, gap - offset), offset)}
            <span className="trial-gap" ref={marker} />
            {mark(text.slice(gap - offset), gap)}
          </>
        ) : (
          mark(text, offset)
        );
      return type || typeof content !== 'string' ? (
        <span className={type ? 'tok-' + type : undefined} key={i}>
          {content}
        </span>
      ) : (
        text
      );
    });
  }, [tokens, diagnostic, source, text, inlineLine]);
  const numbers = useMemo(() => text.split('\n').map((_, i) => i + 1), [text]);
  const updateCursor = () => {
    const before = input.current!.value.slice(0, input.current!.selectionStart).split('\n');
    setCursor({ line: before.length, column: before.at(-1)!.length + 1 });
  };
  const insert = (text: string) => {
    const area = input.current!;
    area.setRangeText(text, area.selectionStart, area.selectionEnd, 'end');
    changeSource(area);
    area.focus();
    updateCursor();
  };
  const toggleComment = () => {
    const area = input.current!;
    const direction = area.selectionDirection;
    const edit = toggleLineComments(area.value, area.selectionStart, area.selectionEnd);
    area.setRangeText(edit.replacement, edit.blockStart, edit.blockEnd);
    area.setSelectionRange(edit.selectionStart, edit.selectionEnd, direction);
    changeSource(area);
    area.focus();
    updateCursor();
  };
  const format = () => {
    const area = input.current!;
    area.focus({ preventScroll: true });
    const before = area.value;
    let after: string;
    try {
      after = formatScript(before);
    } catch {
      setUnformattable(source);
      return;
    }
    if (before === after) return;
    const direction = area.selectionDirection;
    const original: [number, number] = [area.selectionStart, area.selectionEnd];
    const formatted = formattedRange(before, after, ...original);
    const edit = { before, after, original, formatted, direction, native: true };
    lastFormat.current = edit;
    area.setSelectionRange(0, before.length);
    // Use a single native edit so the browser can undo the whole format.
    document.execCommand?.('insertText', false, after);
    if (area.value !== after) {
      edit.native = false;
      area.value = after;
      changeSource(area);
    }
    area.setSelectionRange(...formatted, direction);
    updateCursor();
  };
  useImperativeHandle(handle, () => ({
    format,
    reveal: (location) => {
      const area = input.current!;
      const [start, end] = textareaRange(source, location);
      area.closest('details')?.setAttribute('open', '');
      area.focus({ preventScroll: true });
      area.setSelectionRange(start, end);
      updateCursor();

      // Use the highlighted text to locate the selection, including wrapped lines.
      const walker = document.createTreeWalker(paint.current!, NodeFilter.SHOW_TEXT);
      let offset = start;
      for (let node = walker.nextNode(); node; node = walker.nextNode()) {
        const length = node.textContent!.length;
        if (offset < length) {
          const range = document.createRange();
          range.setStart(node, offset);
          range.collapse(true);
          const { top, bottom, left, right } = range.getBoundingClientRect();
          const box = area.getBoundingClientRect();
          if (left < box.left || right > box.right) {
            area.scrollLeft += left - box.left - box.width / 3;
            paint.current!.scrollLeft = area.scrollLeft;
          }
          if (top < 100 || bottom > window.innerHeight - 110) {
            window.scrollBy({ top: top - window.innerHeight / 3 });
          }
          break;
        }
        offset -= length;
      }
    },
  }));
  return (
    <>
      {unformattable === source && (
        <p className="stale-note" role="alert">
          {tr('Cannot format this script.')}
        </p>
      )}
      <div
        className="editor-shell"
        data-theme={editor.theme}
        style={{ '--editor-font': editor.font + 'px' } as CSSProperties}
      >
        <pre id="line-numbers" aria-hidden="true" hidden={editor.wrap}>
          {inlineLine ? (
            <>
              {numbers.slice(0, inlineLine - 1).join('\n')}
              {inlineLine > 1 && '\n'}
              <span className="trial-number">{inlineLine}</span>
              {'\n'}
              <span className="trial-gap" />
              {numbers.slice(inlineLine).join('\n') + '\n'}
            </>
          ) : (
            numbers.join('\n') + '\n'
          )}
        </pre>
        <div className={`code-content ${editor.wrap ? 'wrapped' : ''}`}>
          <pre ref={paint} id="code-highlight" aria-hidden="true">
            {highlighted}
          </pre>
          <textarea
            ref={input}
            id="script-input"
            aria-label={tr('Simulation configuration')}
            aria-invalid={!!diagnostic}
            aria-describedby={
              inline ? 'trial-diagnostic' : diagnostic && !runtime ? 'diagnostics' : undefined
            }
            onPointerMove={inline && alignPointer}
            onPointerOver={inline && alignPointer}
            onFocus={(event) => {
              const box = panel.current;
              if (!box || !inline) return;
              const shift = event.currentTarget.style.paddingTop ? box.offsetHeight : 0;
              requestAnimationFrame(() => {
                if (!box.isConnected || document.activeElement !== input.current) return;
                inline.dismiss();
                if (shift) window.scrollBy({ top: -shift, behavior: 'instant' });
              });
            }}
            autoCapitalize="off"
            autoComplete="off"
            spellCheck={false}
            wrap={editor.wrap ? 'soft' : 'off'}
            value={text}
            onPaste={({ currentTarget: area }) => {
              pasteOverAll.current =
                area.selectionStart === 0 && area.selectionEnd === area.value.length;
            }}
            onChange={(e) => {
              changeSource(e.currentTarget, (e.nativeEvent as InputEvent).inputType);
              pasteOverAll.current = false;
            }}
            onSelect={updateCursor}
            onKeyDown={(e) => {
              const edit = lastFormat.current;
              if (edit && !edit.native && (e.ctrlKey || e.metaKey) && !e.altKey) {
                const undo = e.code === 'KeyZ' && !e.shiftKey;
                const redo = e.code === 'KeyY' || (e.code === 'KeyZ' && e.shiftKey);
                if ((undo && text === edit.after) || (redo && text === edit.before)) {
                  e.preventDefault();
                  e.currentTarget.value = undo ? edit.before : edit.after;
                  changeSource(e.currentTarget, undo ? 'historyUndo' : 'historyRedo');
                  updateCursor();
                  return;
                }
              }
              if (
                e.altKey &&
                e.shiftKey &&
                !e.ctrlKey &&
                !e.metaKey &&
                e.code === 'KeyF' &&
                !e.nativeEvent.isComposing
              ) {
                e.preventDefault();
                format();
              } else if (e.key === 'Tab') {
                e.preventDefault();
                insert('  ');
              } else if (
                (e.ctrlKey || e.metaKey) &&
                !e.altKey &&
                (e.key === '/' || (!e.shiftKey && e.code === 'Slash'))
              ) {
                e.preventDefault();
                toggleComment();
              }
            }}
            onScroll={() => {
              paint.current!.scrollLeft = input.current!.scrollLeft;
            }}
          />
        </div>
        {inline && (
          <div ref={panel} tabIndex={-1} className="trial-anchor">
            {inline.content}
          </div>
        )}
      </div>
      <div className="editor-status">
        <span id="cursor-status">
          {tr('Ln') + ' '}
          {cursor.line}
          {' ' + tr('· Col') + ' '}
          {cursor.column}
        </span>
        <span>NTE DSL</span>
      </div>
    </>
  );
});
CodeEditor.displayName = 'CodeEditor';
