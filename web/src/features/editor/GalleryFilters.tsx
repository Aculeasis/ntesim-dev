import { Artwork } from '../../components/ui/Artwork';
import { elements } from '../../domain/elements';
import { msg, tr } from '../../domain/locale';
import { hasGalleryMatches, type GalleryFilters } from './snippets';

const arcTypes: Record<string, string> = {
  CHARACTER_GROUP_TYPE_ONE: msg('Solid'),
  CHARACTER_GROUP_TYPE_TWO: msg('Liquid'),
  CHARACTER_GROUP_TYPE_THREE: msg('Plasma'),
  CHARACTER_GROUP_TYPE_FOUR: msg('Gas'),
  CHARACTER_GROUP_TYPE_FIVE: msg('Condensate'),
};

type FilterGroup = { key: keyof GalleryFilters; label: string; values: string[] };
const arcGroup: FilterGroup = {
  key: 'group',
  label: msg('Arc type'),
  values: Object.keys(arcTypes),
};
const characterGroups: FilterGroup[] = [
  { key: 'rarity', label: msg('Grade'), values: ['S', 'A'] },
  { key: 'element', label: msg('Element'), values: elements.map(([, name]) => name) },
  { key: 'role', label: msg('Role'), values: [msg('Damage'), msg('Buff'), msg('Survival')] },
  arcGroup,
];
const weaponGroups: FilterGroup[] = [
  { key: 'rarity', label: msg('Grade'), values: ['S', 'A', 'B'] },
  arcGroup,
];

export function GalleryFilterPanel({
  category,
  filters,
  onChange,
}: {
  category: 'characters' | 'weapons';
  filters: GalleryFilters;
  onChange: (filters: GalleryFilters) => void;
}) {
  const groups = category === 'characters' ? characterGroups : weaponGroups;
  return (
    <div id="gallery-filters">
      {groups.map(({ key, label, values }) => {
        const selected = filters[key] ?? [];
        return (
          <div className="filter-row" key={key} role="group" aria-label={tr(label)}>
            <span>{tr(label)}</span>
            <div className="filter-options">
              {values.map((value) => {
                const active = selected.includes(value);
                const next = active ? selected.filter((v) => v !== value) : [...selected, value];
                // Alternatives in the same group must not mask an incompatible choice.
                const available = hasGalleryMatches(category, {
                  ...filters,
                  [key]: active ? next : [value],
                });
                return (
                  <button
                    key={value}
                    type="button"
                    data-rank={key === 'rarity' ? value : undefined}
                    aria-pressed={active}
                    disabled={!available}
                    onClick={() => onChange({ ...filters, [key]: next })}
                  >
                    {key === 'element' && <Artwork category="elements" id={value} alt="" />}
                    {key === 'group' && (
                      <Artwork category="arcTypes" id={value} alt="" className="arc-icon" />
                    )}
                    {key === 'rarity' ? value : tr(arcTypes[value] ?? value)}
                  </button>
                );
              })}
            </div>
            {key === 'rarity' && (
              <button type="button" className="filter-reset" onClick={() => onChange({})}>
                {tr('Reset')}
              </button>
            )}
          </div>
        );
      })}
    </div>
  );
}
