import { createRequire } from 'node:module';
import type { MarkedToken, Token, Tokens } from '../cache/web/node_modules/marked';

const requireWeb = createRequire(new URL('../cache/web/package.json', import.meta.url));
const { marked }: typeof import('../cache/web/node_modules/marked') = requireWeb('marked');

type ElementName =
  | 'p'
  | 'strong'
  | 'em'
  | 'code'
  | 'ol'
  | 'ul'
  | 'li'
  | 'table'
  | 'thead'
  | 'tbody'
  | 'tr'
  | 'th'
  | 'td';

export type ReferenceNode =
  | string
  | { tag: ElementName; children: ReferenceNode[] }
  | { tag: 'section' | 'subsection'; id: string; title: string; children: ReferenceNode[] }
  | { tag: 'jump' | 'team'; id: string; children: ReferenceNode[] }
  | { tag: 'sample'; language: string; source: string };

export function buildReference(
  markdown: string,
  scripts: { file: string; id: string; selectable: boolean }[],
) {
  const anchors: string[] = [];
  const text = markdown.replace(/^<a id="([a-z0-9-]+)"><\/a>\r?\n(?=##+ )/gm, (_, id) => {
    anchors.push(id);
    return '';
  });
  const [heading, ...tokens] = marked.lexer(text);
  if (anchors.length && anchors.length !== tokens.filter((t) => t.type === 'heading').length)
    throw new Error('Each translated heading must have an explicit anchor');
  if (heading.type !== 'heading' || heading.depth !== 1)
    throw new Error('Missing DSL reference title');
  const ids = new Set<string>();
  const references = new Set<string>();
  const teams = new Map(
    scripts.filter((s) => s.selectable).map((s) => ['../presets/studio/' + s.file, s.id]),
  );
  function row(cells: Tokens.TableCell[]): ReferenceNode {
    return {
      tag: 'tr',
      children: cells.map((cell) => ({
        tag: cell.header ? 'th' : 'td',
        children: cell.tokens.map(convert),
      })),
    };
  }
  function convert(input: Token): ReferenceNode {
    // Only built-in Marked tokens are enabled.
    const token = input as MarkedToken;
    switch (token.type) {
      case 'space':
        return '';
      case 'text':
      case 'escape':
        return token.text;
      case 'codespan':
        return { tag: 'code', children: [token.text] };
      case 'code':
        return { tag: 'sample', language: token.lang ?? '', source: token.text };
      case 'paragraph':
      case 'strong':
      case 'em':
        return {
          tag: token.type === 'paragraph' ? 'p' : token.type,
          children: token.tokens.map(convert),
        };
      case 'heading': {
        const title = token.text.replaceAll('`', '');
        const id =
          anchors.shift() ??
          title
            .toLowerCase()
            .replace(/[^\w -]/g, '')
            .replaceAll(' ', '-');
        if (ids.has(id)) throw new Error('Duplicate DSL heading: ' + id);
        ids.add(id);
        return {
          tag: token.depth === 2 ? 'section' : 'subsection',
          title,
          id,
          children: token.tokens.map(convert),
        };
      }
      case 'link': {
        const children = token.tokens.map(convert);
        if (token.href.startsWith('#')) {
          const id = token.href.slice(1);
          references.add(id);
          return { tag: 'jump', id, children };
        }
        const id = teams.get(token.href);
        if (!id) throw new Error('Unknown Studio team link: ' + token.href);
        return { tag: 'team', id, children };
      }
      case 'list':
        return { tag: token.ordered ? 'ol' : 'ul', children: token.items.map(convert) };
      case 'list_item':
        return {
          tag: 'li',
          children: token.tokens.flatMap((item: Token) =>
            item.type === 'text' && item.tokens ? item.tokens.map(convert) : [convert(item)],
          ),
        };
      case 'table':
        return {
          tag: 'table',
          children: [
            { tag: 'thead', children: [row(token.header)] },
            { tag: 'tbody', children: token.rows.map(row) },
          ],
        };
      default:
        throw new Error('Unsupported DSL reference markup: ' + token.type);
    }
  }
  const content = tokens.map(convert);
  for (const id of references) {
    if (!ids.has(id)) throw new Error('Unknown DSL reference anchor: ' + id);
  }
  return { title: String(heading.text), content };
}
