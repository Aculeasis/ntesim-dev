import { tr } from '../../domain/locale';
import type { CSSProperties } from 'react';
import type { TeamActor } from '../../domain/contracts/team-list';
import { CATALOG } from '../../domain/catalog';
import { Artwork } from '../../components/ui/Artwork';
import { elementColors } from '../../components/ui/format';

export function CompactCharacter({ actor }: { actor?: TeamActor }) {
  if (!actor)
    return (
      <div className="compact-character empty-slot" aria-label={tr('Empty slot')}>
        <span>{tr('Empty slot')}</span>
      </div>
    );
  const character = CATALOG.characters.find((c) => c.id === actor.character_id);
  const weapon = actor.weapon;
  const weaponName = weapon && (CATALOG.weapons[weapon.id.toLowerCase()] ?? weapon.id);
  const set = actor.set;
  const gear = [
    weapon
      ? tr(
          '{0} · T{1} · Lvl {2}/{3}',
          weaponName,
          weapon.refinement,
          weapon.level,
          weapon.max_level,
        )
      : tr('No Arc equipped'),
    set
      ? tr('{0} · {1}-piece set', CATALOG.sets[set.id] ?? set.id, set.count)
      : tr('No cartridge set'),
  ].join('\n');
  return (
    <div
      className="compact-character"
      data-character-id={actor.character_id}
      style={{ '--element': elementColors[character?.element ?? ''] } as CSSProperties}
    >
      <Artwork
        category="characters"
        id={character?.slug}
        alt={character?.name ?? actor.character_id}
        className="compact-portrait"
      />
      <strong>{character?.name ?? actor.character_id}</strong>
      <small>
        A{actor.awakening.length}
        {' ' + tr('· Lvl') + ' '}
        {actor.level}
      </small>
      <span className="compact-equipment" tabIndex={0} aria-label={gear} title={gear}>
        {character && (
          <Artwork category="elements" id={character.element} alt={tr(character.element)} />
        )}
        {weapon && (
          <span>
            <Artwork category="weapons" id={weapon.id.toLowerCase()} alt={weaponName!} />
            <small>T{weapon.refinement}</small>
          </span>
        )}
        {set && (
          <span>
            <Artwork category="cartridges" id={set.id} alt={CATALOG.sets[set.id] ?? set.id} />
            <small>{set.count}</small>
          </span>
        )}
        <span className="compact-gear-details">{gear}</span>
      </span>
    </div>
  );
}
