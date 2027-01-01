import { msg, tr } from '../../domain/locale';

export const sourceModes = { full: msg('Detailed'), comp: msg('By ability') };

export function Segment<T extends string>({
  label,
  options,
  selected,
  onChange,
}: {
  label: string;
  options: Record<T, string>;
  selected: T;
  onChange: (value: T) => void;
}) {
  return (
    <div className="segment" role="group" aria-label={label}>
      {(Object.keys(options) as T[]).map((id) => (
        <button
          type="button"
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
