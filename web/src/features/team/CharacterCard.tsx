import { tr } from '../../domain/locale';
import type { EditCard, BuildField } from './BuildDialog';
import type { ReactNode } from 'react';
import type { CSSProperties } from 'react';
import { CATALOG } from '../../domain/catalog';
import type { ActorInspection } from '../../domain/contracts/script';
import { Artwork, Icon } from '../../components/ui/Artwork';
import { Tooltip } from '../../components/ui/Tooltip';
import { elementColors, palette } from '../../components/ui/format';
import { CharacterStats } from './CharacterStats';
export function CharacterCard({
  actor: a,
  index,
  active,
  expanded,
  onToggle,
  onEdit,
}: {
  actor: ActorInspection;
  index: number;
  active: boolean;
  expanded: boolean;
  onToggle: () => void;
  onEdit?: EditCard;
}) {
  const c = CATALOG.characters.find((c) => c.id === a.character_id);
  const weaponId = a.weapon?.id.toLowerCase();
  const weapon = weaponId ? CATALOG.weapons[weaponId] || a.weapon!.id : null;
  const set = a.set ? CATALOG.sets[a.set.id] || a.set.id : null;
  const edit = (field: BuildField, content: ReactNode) =>
    onEdit ? (
      <button
        className={field === 'set' ? 'card-field hint' : 'card-field'}
        type="button"
        onClick={() => onEdit(a, field)}
        aria-label={tr('Edit') + ' ' + (c?.name ?? a.character_id) + ' ' + tr(field)}
      >
        {content}
      </button>
    ) : (
      content
    );
  return (
    <article
      className="character-card"
      data-character-id={a.character_id}
      data-active={active}
      style={
        {
          '--character': palette[index % 4],
          '--element': elementColors[c?.element ?? ''],
        } as CSSProperties
      }
    >
      <div className="character-header">
        <Artwork
          category="characters"
          id={c?.slug}
          alt={c?.name ?? a.character_id}
          className="character-portrait"
        />
        {onEdit && (
          <button
            className="portrait-details"
            aria-label={tr('View') + ' ' + c?.name + ' ' + tr('details')}
            onClick={() => onEdit(a, 'details')}
          />
        )}
        <button
          className="card-toggle"
          data-toggle={index}
          aria-label={tr('Toggle all character stats')}
          aria-expanded={expanded}
          onClick={onToggle}
        >
          <Icon name={expanded ? 'collapse' : 'expand'} />
        </button>
        <div
          className="character-title"
          title={tr('Selected awakenings: {0}', a.awakening.join(', ') || tr('none'))}
        >
          {edit('awakening', <>A{a.awakening.length}</>)} {c?.name ?? a.character_id}
        </div>
        <div className="character-level">
          {edit(
            'level',
            <>
              {tr('Lvl') + ' '}
              {a.level} / {a.max_level ?? a.level}
            </>,
          )}
          {active ? ' ' + tr('· Active') : ''}
        </div>
        <div className="character-talent">
          {edit(
            'talent',
            <>
              {tr('Skills') + ' '}
              {[...a.talent_levels, a.purchased_qte_level].join(' / ')}
            </>,
          )}
        </div>
        <div className="character-equipment">
          {c && (
            <span className="element-item hint" tabIndex={0}>
              <Artwork category="elements" id={c.element} alt={tr(c.element)} />
              <Tooltip label={tr(c.element)} />
            </span>
          )}
          {onEdit
            ? edit(
                'set',
                <span className="set-item">
                  {a.set ? (
                    <>
                      <Artwork category="cartridges" id={a.set.id} alt={set!} />
                      <span>{a.set.count}</span>
                    </>
                  ) : (
                    tr('+ Set')
                  )}
                  <Tooltip label={set ?? tr('Choose a set')} />
                </span>,
              )
            : a.set && (
                <span className="set-item hint" tabIndex={0}>
                  <Artwork category="cartridges" id={a.set.id} alt={set!} />
                  <span>{a.set.count}</span>
                  <Tooltip label={set!}>
                    {a.set.count}
                    {tr('-piece set')}
                  </Tooltip>
                </span>
              )}
        </div>
      </div>
      <div className="weapon-card">
        {onEdit && (
          <button
            className="weapon-edit"
            aria-label={tr('Edit') + ' ' + c?.name + ' ' + tr('weapon')}
            onClick={() => onEdit(a, 'weapon')}
          />
        )}
        <Artwork category="weapons" id={weaponId} alt={weapon || tr('No weapon')} />
        <div>
          <span title={weapon ?? undefined}>{weapon ?? tr('No weapon equipped')}</span>
          <small>
            {a.weapon ? (
              <>
                <b>T{a.weapon.refinement}</b> ·{' '}
                {tr('Lvl {0} / {1}', a.weapon.level, a.weapon.max_level)}
              </>
            ) : (
              tr('Unequipped build')
            )}
          </small>
        </div>
      </div>
      <div className="card-details" hidden={!expanded}>
        <CharacterStats actor={a} />
      </div>
    </article>
  );
}
