import type { EditCard } from './BuildDialog';
import { useState } from 'react';
import type { PartyInspection } from '../../domain/contracts/script';
import { CharacterCard } from './CharacterCard';
export function TeamCardsPlaceholder() {
  return (
    <>
      {Array.from({ length: 4 }, (_, slot) => (
        <div key={slot} className="character-card team-card-loading" aria-hidden="true">
          <div className="character-header">
            <span className="team-loading-line" />
          </div>
          <div className="weapon-card">
            <span className="team-loading-line" />
          </div>
        </div>
      ))}
    </>
  );
}

export function TeamCards({
  party,
  initialExpanded = false,
  onEdit,
}: {
  party: PartyInspection;
  initialExpanded?: boolean;
  onEdit?: EditCard;
}) {
  const [expanded, setExpanded] = useState(initialExpanded);
  return (
    <>
      {party.actors.map((actor, index) => (
        <CharacterCard
          key={actor.slot}
          actor={actor}
          index={index}
          active={actor.slot === party.active_actor_index}
          expanded={expanded}
          onToggle={() => setExpanded((v) => !v)}
          onEdit={onEdit}
        />
      ))}
    </>
  );
}
