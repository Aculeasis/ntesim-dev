import { CATALOG } from '../../domain/catalog';
import { Artwork } from '../../components/ui/Artwork';
import { format } from '../../components/ui/format';
import { fixed, tr } from '../../domain/locale';
import { display } from '../../domain/localization';

export const tone = (delta: number) => (delta > 0 ? 'plus' : delta < 0 ? 'minus' : 'muted');
export const signed = (n: number, digits = 0) => {
  if (!n) return '0';
  const value = format(Math.abs(n), Math.abs(n) < 1 ? Math.max(3, digits) : digits);
  return (n > 0 ? '+' : '−') + (value === '0' ? '<' + fixed(0.001, 3) : value);
};
export const percent = (a: number, b: number) =>
  a === 0 ? '—' : (b > a ? '+' : b < a ? '−' : '') + fixed(Math.abs(((b - a) * 100) / a), 2) + '%';
const paths = {
  arrow: 'M4 12h16m-7-7 7 7-7 7',
  swap: 'M3 7h17m-4-4 4 4-4 4M21 17H4m4-4-4 4 4 4',
  pin: 'm3 21 6-6m-5-3 2-2 4 .3 5-6-.2-2 7 7-2-.2-6 5 .3 4-2 2Z',
  check: 'm4 12 5 5L20 6',
  verify: 'M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0M7 12l3 3 7-7',
  refresh: 'M20 9a9 9 0 1 0 0 7M20 3v6h-6',
  chart: 'M2 19h20M3 14l5-6 5 4 8-9m-6 0h6v6',
  diff: 'M9 8V3H4v18h5v-5m6-8V3h5v18h-5v-5M3 12h6m6 0h6m-3-3v6',
  filter: 'M3 5h18l-7 8v6l-4 2v-8Z',
  down: 'M5 9l7 7 7-7',
  target: 'M20 12a8 8 0 1 1-16 0 8 8 0 1 1 16 0M12 1v6m0 10v6M1 12h6m10 0h6',
  bolt: 'M14 2 4 14h7l-1 8 10-13h-7Z',
  clock: 'M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0M12 6v6l4 2',
  search: 'M17 10a7 7 0 1 1-14 0 7 7 0 1 1 14 0m-2 5 6 6',
};
export function Glyph({ name, size = 16 }: { name: keyof typeof paths; size?: number }) {
  return (
    <svg
      className="ic"
      aria-hidden="true"
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.75"
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      <path d={paths[name]} />
    </svg>
  );
}
export function Badge({ side }: { side: 'A' | 'B' }) {
  return <span className={'badge side' + side}>{side}</span>;
}
export function Avatar({ id }: { id: string }) {
  const slug = CATALOG.characters.find((c) => c.id === id)?.slug;
  return (
    <span className="avatar" title={display.character(id)}>
      <Artwork category="characters" id={slug} className={'art ' + slug} alt="" />
    </span>
  );
}
export function Faces({ team }: { team: string[] }) {
  return (
    <span className="faces">
      {team.map((id, i) => (
        <Avatar key={i} id={id} />
      ))}
    </span>
  );
}
export function Segment<T extends string>({
  options,
  selected,
  onChange,
}: {
  options: Record<T, string>;
  selected: T;
  onChange: (value: T) => void;
}) {
  return (
    <div className="segment">
      {(Object.keys(options) as T[]).map((id) => (
        <button
          key={id}
          aria-pressed={selected === id}
          className={selected === id ? 'on' : ''}
          onClick={() => onChange(id)}
        >
          {tr(options[id])}
        </button>
      ))}
    </div>
  );
}
