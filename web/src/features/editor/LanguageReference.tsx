import { createElement, useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import reference from '../../../../docs/NTE_DSL.md';
import type { ReferenceNode } from '../../../reference';
import { ReferenceContext } from '../../components/ui/ReferenceLink';
import { Dialog } from '../../components/ui/Dialog';
import { highlightTokens } from './highlight';
import { ReferenceSearch } from './ReferenceSearch';

const sections = reference.content.flatMap((node) =>
  typeof node !== 'string' && node.tag === 'section' ? [{ id: node.id, title: node.title }] : [],
);
sections.push({ id: 'editor-shortcuts', title: 'Editor shortcuts' });

function jump(id: string) {
  const target = document.getElementById('dsl-' + id)!;
  target.focus({ preventScroll: true });
  if (id === sections[0].id) target.parentElement!.scrollTop = 0;
  else target.scrollIntoView({ block: 'start' });
}

function Sample({ source, language }: { source: string; language: string }) {
  const tokens = useMemo(
    () => (language === 'nte' ? highlightTokens(source) : null),
    [source, language],
  );
  const [status, setStatus] = useState('Copy');
  const code = useRef<HTMLElement>(null);
  useEffect(() => {
    if (status === 'Copy') return;
    const timeout = setTimeout(() => setStatus('Copy'), 3000);
    return () => clearTimeout(timeout);
  }, [status]);

  const copy = async () => {
    try {
      await navigator.clipboard.writeText(source);
      setStatus('Copied');
    } catch {
      if (!code.current) return;
      window.getSelection()?.selectAllChildren(code.current);
      setStatus('Select and copy manually');
    }
  };
  return (
    <div className="dsl-sample">
      <div>
        <span>{language.toUpperCase()}</span>
        <button onClick={copy} aria-live="polite">
          {status}
        </button>
      </div>
      <pre>
        <code ref={code}>
          {tokens
            ? tokens.map(({ type, text }, i) =>
                type ? (
                  <span key={i} className={'tok-' + type}>
                    {text}
                  </span>
                ) : (
                  text
                ),
              )
            : source}
        </code>
      </pre>
    </div>
  );
}

function render(node: ReferenceNode, key: number): ReactNode {
  if (typeof node === 'string') return node;
  if (node.tag === 'sample')
    return <Sample key={key} source={node.source} language={node.language} />;
  const children = node.children.map(render);
  switch (node.tag) {
    case 'section':
    case 'subsection':
      return createElement(
        node.tag === 'section' ? 'h3' : 'h4',
        {
          key,
          id: 'dsl-' + node.id,
          tabIndex: -1,
        },
        children,
      );
    case 'jump':
      return (
        <button key={key} className="text-button" onClick={() => jump(node.id)}>
          {children}
        </button>
      );
    case 'team':
      return (
        <a
          key={key}
          href={'#t/' + node.id}
          target="_blank"
          rel="noopener"
          title="Open in a new Studio tab"
        >
          {children} <span aria-hidden="true">↗</span>
        </a>
      );
    case 'table':
      return (
        <div key={key} className="dsl-table">
          <table>{children}</table>
        </div>
      );
    default:
      return createElement(node.tag, { key }, children);
  }
}

export function LanguageReference({
  onClose,
  initialSection,
}: {
  onClose: () => void;
  initialSection?: string;
}) {
  useEffect(() => {
    if (initialSection) jump(initialSection);
  }, [initialSection]);
  const content = useMemo(() => reference.content.map(render), []);
  const reader = useRef<HTMLElement>(null);
  const [active, setActive] = useState(sections[0].id);
  const updateSection = () => {
    const article = reader.current!;
    const start = article.getBoundingClientRect().top + article.clientHeight / 3 + 1;
    const end = article.scrollTop + article.clientHeight >= article.scrollHeight - 1;
    const section = end
      ? sections.at(-1)
      : sections.findLast(
          ({ id }) => document.getElementById('dsl-' + id)!.getBoundingClientRect().top <= start,
        );
    setActive(section?.id ?? sections[0].id);
  };
  useEffect(() => {
    document.querySelector('#language-dialog [aria-current]')?.scrollIntoView({ block: 'nearest' });
  }, [active]);
  return (
    <Dialog id="language-dialog" title={reference.title} onClose={onClose} customHeading>
      <div className="dsl-header">
        <h2 id="language-dialog-title" tabIndex={-1}>
          <svg
            width="23"
            height="23"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.7"
            strokeLinejoin="round"
            aria-hidden="true"
          >
            <path d="M12 6Q7 3 2 5v14q5-2 10 1 5-3 10-1V5q-5-2-10 1v14" />
          </svg>
          {reference.title}
        </h2>
        <ReferenceSearch reader={reader} />
        <button className="dialog-close" aria-label="Close reference" onClick={onClose}>
          ×
        </button>
      </div>
      <nav aria-label="Reference sections">
        {sections.map(({ id, title }) => (
          <button
            key={id}
            aria-current={id === active ? 'location' : undefined}
            onClick={() => jump(id)}
          >
            {title}
          </button>
        ))}
      </nav>
      <select
        aria-label="Go to section"
        value={active}
        onChange={(event) => jump(event.target.value)}
      >
        {sections.map(({ id, title }) => (
          <option key={id} value={id}>
            {title}
          </option>
        ))}
      </select>
      <article ref={reader} onScroll={updateSection} tabIndex={0} aria-label="Language guide">
        {content}
        <h3 id="dsl-editor-shortcuts" tabIndex={-1}>
          Editor shortcuts
        </h3>
        <ul>
          <li>
            <kbd>Ctrl + Enter</kbd> Run the simulation
          </li>
          <li>
            <kbd>Ctrl + K</kbd> Search actions
          </li>
          <li>
            <kbd>Ctrl + /</kbd> Toggle line comments
          </li>
          <li>
            <kbd>Tab</kbd> Indent
          </li>
        </ul>
      </article>
    </Dialog>
  );
}

export function ReferenceProvider({ children }: { children: ReactNode }) {
  const [section, open] = useState('');
  return (
    <ReferenceContext.Provider value={open}>
      {children}
      {section && <LanguageReference initialSection={section} onClose={() => open('')} />}
    </ReferenceContext.Provider>
  );
}
