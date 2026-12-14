import { tr } from '../../domain/locale';
import { CATALOG } from '../../domain/catalog';
import { Artwork } from '../../components/ui/Artwork';

export function RosterPicker({
  mode,
  selected,
  counts,
  onChange,
}: {
  mode: 'include' | 'exclude';
  selected: string[];
  counts: Map<string, number>;
  onChange: (ids: string[]) => void;
}) {
  return (
    <div
      className="roster-picker"
      id="roster-picker"
      role="group"
      aria-label={tr('{0} characters', mode === 'include' ? tr('Include') : tr('Exclude'))}
    >
      <button className="roster-clear" onClick={() => onChange([])}>
        {tr('Clear All')}
      </button>
      <div className="roster-grid">
        {[...CATALOG.characters]
          .sort((a, b) => a.name.localeCompare(b.name))
          .map((character) => {
            const count = counts.get(character.id) ?? 0;
            return (
              <button
                key={character.id}
                aria-pressed={selected.includes(character.id)}
                aria-label={character.name}
                onClick={() =>
                  onChange(
                    selected.includes(character.id)
                      ? selected.filter((id) => id !== character.id)
                      : [...selected, character.id],
                  )
                }
              >
                <Artwork category="characters" id={character.slug} alt="" />
                {count > 0 && (
                  <span className="roster-count" aria-hidden="true">
                    {count}
                  </span>
                )}
                <span>{character.name}</span>
              </button>
            );
          })}
      </div>
    </div>
  );
}
