import type { EditCard } from './BuildDialog';
import { useState } from 'react';
import type { PartyInspection } from '../../domain/contracts/script';
import { CharacterCard } from './CharacterCard';
export function TeamCards({
  party,
  initialExpanded = false,
  onEdit,
}: {
  party: PartyInspection;
  initialExpanded?: boolean;
  onEdit?: EditCard;
}) {
  const [expanded, setExpanded] = useState(initialExpanded),
    [mode, setMode] = useState('total');
  return (
    <>
      {party.actors.map((actor, index) => (
        <CharacterCard
          key={actor.slot}
          actor={actor}
          index={index}
          active={actor.slot === party.active_actor_index}
          expanded={expanded}
          statsMode={mode}
          onToggle={() => setExpanded((v) => !v)}
          onEdit={onEdit}
          onInspect={() => {
            setMode((v) => (v === 'total' ? 'equipment' : 'total'));
            setExpanded(true);
          }}
        />
      ))}
    </>
  );
}
