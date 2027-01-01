import { tr } from '../../domain/locale';
import { useLayoutEffect, useRef, useState, type CSSProperties } from 'react';
import type { TeamActor } from '../../domain/contracts/team-list';
import { avatarLabel } from '../../domain/team-list';
import { CATALOG } from '../../domain/catalog';
import { Artwork } from '../../components/ui/Artwork';
import { tooltipLayout } from '../../components/ui/Tooltip';
import { elementColors } from '../../components/ui/format';

function GearDetails({ gear }: { gear: string }) {
  const ref = useRef<HTMLSpanElement>(null);
  useLayoutEffect(() => {
    const tip = ref.current;
    const anchor = tip?.parentElement;
    const list = anchor?.closest<HTMLElement>('.team-list-rows');
    if (!tip || !anchor || !list) return;
    const place = () => {
      const bounds = list.getBoundingClientRect();
      const rect = anchor.getBoundingClientRect();
      const left = rect.left - bounds.left;
      const top = rect.top - bounds.top;
      const bottom = rect.bottom - bounds.top;
      tip.hidden = bottom <= 0 || top >= list.clientHeight;
      if (tip.hidden) return;
      const position = tooltipLayout({
        host: { left, top, bottom },
        box: tip.getBoundingClientRect(),
        viewport: { width: list.clientWidth, height: list.clientHeight },
      });
      tip.style.left = position.left - left + 'px';
      tip.style.top = position.top - top + 'px';
    };
    place();
    list.addEventListener('scroll', place);
    window.addEventListener('resize', place);
    return () => {
      list.removeEventListener('scroll', place);
      window.removeEventListener('resize', place);
    };
  }, [gear]);
  return (
    <span ref={ref} className="compact-gear-details" role="tooltip">
      {gear}
    </span>
  );
}

export function CompactCharacter({ actor }: { actor?: TeamActor }) {
  const [inspect, setInspect] = useState(false);
  if (!actor)
    return (
      <div className="compact-character empty-slot" aria-label={tr('Empty slot')}>
        <span>{tr('Empty slot')}</span>
      </div>
    );
  const character = CATALOG.characters.find((c) => c.id === actor.character_id);
  const name = character?.name ?? actor.character_id;
  const label = actor.gender ? name + ' (' + avatarLabel(actor.gender) + ')' : name;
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
        alt={label}
        className="compact-portrait"
      />
      <strong>{label}</strong>
      <small>
        A{actor.awakening.length}
        {' ' + tr('· Lvl') + ' '}
        {actor.level}
      </small>
      <span
        className="compact-equipment"
        tabIndex={0}
        aria-label={gear}
        onPointerEnter={() => setInspect(true)}
        onPointerLeave={() => setInspect(false)}
        onFocus={() => setInspect(true)}
        onBlur={() => setInspect(false)}
      >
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
        {inspect && <GearDetails gear={gear} />}
      </span>
    </div>
  );
}
