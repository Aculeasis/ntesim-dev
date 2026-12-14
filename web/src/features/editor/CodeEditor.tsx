import { tr } from '../../domain/locale';
import {
  forwardRef,
  useImperativeHandle,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
  type CSSProperties,
} from 'react';
import type { DisplayConfig } from '../../domain/contracts/display';
import type { SourceLocation, ScriptDiagnostic } from '../../domain/contracts/script';
import { textareaRange } from '../../components/ui/textareaRange';
import { toggleLineComments } from './comments';
import { highlightTokens } from './highlight';
export interface EditorHandle {
  reveal: (location: SourceLocation) => void;
}

export const CodeEditor = forwardRef<
  EditorHandle,
  {
    diagnostic?: ScriptDiagnostic;
    source: string;
    onChange: (source: string, replaced?: boolean) => void;
    editor: DisplayConfig['editor'];
  }
>(({ source, onChange, editor, diagnostic }, handle) => {
  const pasteOverAll = useRef(false);
  const input = useRef<HTMLTextAreaElement>(null),
    paint = useRef<HTMLPreElement>(null),
    [cursor, setCursor] = useState({ line: 1, column: 1 });
  const text = useMemo(() => source.replace(/\r\n?/g, '\n'), [source]);
  // Diagnostics and the last-valid-team notice can both change height above the code.
  const topBeforeEdit = useRef<number | null>(null);
  const changeSource = (area: HTMLTextAreaElement, replaced = false) => {
    topBeforeEdit.current =
      replaced || area.value === source ? null : area.getBoundingClientRect().top;
    onChange(area.value, replaced);
  };
  useLayoutEffect(() => {
    const area = input.current;
    const top = topBeforeEdit.current;
    topBeforeEdit.current = null;
    if (top === null || !area || document.activeElement !== area) return;
    const shift = area.getBoundingClientRect().top - top;
    if (shift) window.scrollBy({ top: shift, behavior: 'instant' });
  }, [source]);
  const tokens = useMemo(() => highlightTokens(text), [text]);
  const highlighted = useMemo(() => {
    const [start, end] = diagnostic ? textareaRange(source, diagnostic.loc) : [-1, -1];
    let cursor = 0;
    return tokens.map(({ type, text }, i) => {
      const from = Math.max(0, start - cursor),
        to = Math.min(text.length, Math.max(end, start + 1) - cursor);
      cursor += text.length;
      const content =
        from < to ? (
          <>
            {text.slice(0, from)}
            <span className="source-error">{text.slice(from, to)}</span>
            {text.slice(to)}
          </>
        ) : (
          text
        );
      return type || from < to ? (
        <span className={type ? 'tok-' + type : undefined} key={i}>
          {content}
        </span>
      ) : (
        text
      );
    });
  }, [tokens, diagnostic, source]);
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
  useImperativeHandle(handle, () => ({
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
      <div
        className="editor-shell"
        data-theme={editor.theme}
        style={{ '--editor-font': editor.font + 'px' } as CSSProperties}
      >
        <pre id="line-numbers" aria-hidden="true" hidden={editor.wrap}>
          {text
            .split('\n')
            .map((_, i) => i + 1)
            .join('\n') + '\n'}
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
            aria-describedby={diagnostic ? 'diagnostics' : undefined}
            autoCapitalize="off"
            autoComplete="off"
            spellCheck={false}
            wrap={editor.wrap ? 'soft' : 'off'}
            value={source}
            onPaste={({ currentTarget: area }) => {
              pasteOverAll.current =
                area.selectionStart === 0 && area.selectionEnd === area.value.length;
            }}
            onChange={(e) => {
              const paste = (e.nativeEvent as InputEvent).inputType === 'insertFromPaste';
              changeSource(e.currentTarget, paste && pasteOverAll.current);
              pasteOverAll.current = false;
            }}
            onSelect={updateCursor}
            onKeyDown={(e) => {
              if (e.key === 'Tab') {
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
