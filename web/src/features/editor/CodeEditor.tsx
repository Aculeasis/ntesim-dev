import {
  forwardRef,
  useImperativeHandle,
  useMemo,
  useRef,
  useState,
  type CSSProperties,
} from 'react';
import type { DisplayConfig } from '../../domain/contracts/display';
import type { SourceLocation } from '../../domain/contracts/script';
import { toggleLineComments } from './comments';
import { highlightTokens } from './highlight';
export interface EditorHandle {
  reveal: (location: SourceLocation) => void;
}

export function textareaRange(
  source: string,
  location: Pick<SourceLocation, 'offset' | 'length'>,
): [number, number] {
  // HTML textareas normalize line endings; keep the authored source untouched.
  const offset = (raw: number) => source.slice(0, raw).replace(/\r\n?/g, '\n').length;
  return [offset(location.offset), offset(location.offset + location.length)];
}
export const CodeEditor = forwardRef<
  EditorHandle,
  { source: string; onChange: (source: string) => void; editor: DisplayConfig['editor'] }
>(({ source, onChange, editor }, handle) => {
  const input = useRef<HTMLTextAreaElement>(null),
    paint = useRef<HTMLPreElement>(null),
    [cursor, setCursor] = useState({ line: 1, column: 1 });
  const text = useMemo(() => source.replace(/\r\n?/g, '\n'), [source]);
  const tokens = useMemo(() => highlightTokens(text), [text]);
  const updateCursor = () => {
    const before = input.current!.value.slice(0, input.current!.selectionStart).split('\n');
    setCursor({ line: before.length, column: before.at(-1)!.length + 1 });
  };
  const insert = (text: string) => {
    const area = input.current!;
    area.setRangeText(text, area.selectionStart, area.selectionEnd, 'end');
    onChange(area.value);
    area.focus();
    updateCursor();
  };
  const toggleComment = () => {
    const area = input.current!;
    const direction = area.selectionDirection;
    const edit = toggleLineComments(area.value, area.selectionStart, area.selectionEnd);
    area.setRangeText(edit.replacement, edit.blockStart, edit.blockEnd);
    area.setSelectionRange(edit.selectionStart, edit.selectionEnd, direction);
    onChange(area.value);
    area.focus();
    updateCursor();
  };
  useImperativeHandle(handle, () => ({
    reveal: (location) => {
      const area = input.current!;
      const [start, end] = textareaRange(source, location);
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
          const { top, bottom } = range.getBoundingClientRect();
          if (top < 0 || bottom > window.innerHeight) {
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
            {tokens.map((token, i) =>
              token.type ? (
                <span className={'tok-' + token.type} key={i}>
                  {token.text}
                </span>
              ) : (
                token.text
              ),
            )}
          </pre>
          <textarea
            ref={input}
            id="script-input"
            aria-label="Simulation configuration"
            autoCapitalize="off"
            autoComplete="off"
            spellCheck={false}
            wrap={editor.wrap ? 'soft' : 'off'}
            value={source}
            onChange={(e) => onChange(e.target.value)}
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
          Ln {cursor.line} · Col {cursor.column}
        </span>
        <span>NTE DSL</span>
      </div>
    </>
  );
});
CodeEditor.displayName = 'CodeEditor';
