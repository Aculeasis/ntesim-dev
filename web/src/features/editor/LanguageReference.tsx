import { msg, tr, pack, locale } from '../../domain/locale';
import { createElement, useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import englishReference from '../../../../docs/NTE_DSL.md';
import type { ReferenceNode } from '../../../reference';
import { ReferenceContext, ReferenceIcon } from '../../components/ui/ReferenceLink';
import { Dialog } from '../../components/ui/Dialog';
import { highlightTokens } from './highlight';
import { ReferenceSearch } from './ReferenceSearch';

function jump(id: string) {
  const target = document.getElementById('dsl-' + id);
  if (!target) return;
  target.focus({ preventScroll: true });
  if (target === target.parentElement?.querySelector('[id^=dsl-]'))
    target.parentElement!.scrollTop = 0;
  else target.scrollIntoView({ block: 'start' });
}

function Sample({ source, language }: { source: string; language: string }) {
  const tokens = useMemo(
    () => (language === 'nte' ? highlightTokens(source) : null),
    [source, language],
  );
  const [status, setStatus] = useState<string>(msg('Copy'));
  const code = useRef<HTMLElement>(null);
  useEffect(() => {
    if (status === 'Copy') return;
    const timeout = setTimeout(() => setStatus(msg('Copy')), 3000);
    return () => clearTimeout(timeout);
  }, [status]);

  const copy = async () => {
    try {
      await navigator.clipboard.writeText(source);
      setStatus(msg('Copied'));
    } catch {
      if (!code.current) return;
      window.getSelection()?.selectAllChildren(code.current);
      setStatus(msg('Select and copy manually'));
    }
  };
  return (
    <div className="dsl-sample">
      <div>
        <span>{language.toUpperCase()}</span>
        <button onClick={copy} aria-live="polite">
          {tr(status)}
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
          title={tr('Open in a new Studio tab')}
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
  const translated = pack?.reference;
  const reference =
    translated &&
    (!initialSection ||
      initialSection === 'editor-shortcuts' ||
      translated.content.some(
        (node) => typeof node !== 'string' && 'id' in node && node.id === initialSection,
      ))
      ? translated
      : englishReference;
  const sections = reference.content.flatMap((node) =>
    typeof node !== 'string' && node.tag === 'section' ? [{ id: node.id, title: node.title }] : [],
  );
  sections.push({ id: 'editor-shortcuts', title: tr('Editor shortcuts') });

  useEffect(() => {
    if (initialSection) jump(initialSection);
  }, [initialSection, reference]);
  const content = useMemo(() => reference.content.map(render), [reference]);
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
          <ReferenceIcon size={23} />
          {reference.title}
        </h2>
        <ReferenceSearch key={locale} reader={reader} />
        <button className="dialog-close" aria-label={tr('Close reference')} onClick={onClose}>
          ×
        </button>
      </div>
      <nav aria-label={tr('Reference sections')}>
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
        aria-label={tr('Go to section')}
        value={active}
        onChange={(event) => jump(event.target.value)}
      >
        {sections.map(({ id, title }) => (
          <option key={id} value={id}>
            {title}
          </option>
        ))}
      </select>
      <article ref={reader} onScroll={updateSection} tabIndex={0} aria-label={tr('Language guide')}>
        {content}
        <h3 id="dsl-editor-shortcuts" tabIndex={-1}>
          {tr('Editor shortcuts')}
        </h3>
        <ul>
          <li>
            <kbd>Ctrl + Enter</kbd>
            {' ' + tr('Run the simulation')}
          </li>
          <li>
            <kbd>Ctrl + K</kbd>
            {' ' + tr('Search actions')}
          </li>
          <li>
            <kbd>Ctrl + /</kbd>
            {' ' + tr('Toggle line comments')}
          </li>
          <li>
            <kbd>Shift + Alt + F</kbd>
            {' ' + tr('Format script')}
          </li>
          <li>
            <kbd>Tab</kbd>
            {' ' + tr('Indent')}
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
