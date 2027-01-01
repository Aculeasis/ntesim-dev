export interface HpCostEvent {
  timestamp_us: number;
  actor_index: number;
  source: string;
  amount: number | bigint;
}

export interface ActorDamageReceipt {
  event_index: number;
  time_us: number;
  actor_index: number;
  delivered_damage: number;
  redirected?: ActorDamageReceipt[];
  defense_mitigation?: {
    damage_before_defense: number;
    source_target_index: number;
    source_level: number;
    recipient_defense: import('./ratio').ExactFraction;
  };
  prevented_hp_loss?: number;
  absorbed_by_shields?: { shield: string; amount: number }[];
  absorbed_by_effects?: {
    effect_id: string;
    source_actor_index: number;
    broken_shield: string;
    amount: number;
  }[];
  hp_before: number;
  actual_hp_loss: number;
  overflow: number;
  hp_after: number;
  defeated: boolean;
}

export interface HpCostReceipt {
  event_index: number;
  time_us: number;
  actor_index: number;
  source: string;
  requested_hp: number | string;
  hp_before: number;
  actual_hp_loss: number;
  hp_after: number;
}

export interface StructuralHpChange {
  time_us: number;
  source_actor_index: number;
  recipient: { kind: 'actor' | 'target'; index: number };
  cause: 'party_membership' | 'base_hp' | 'transfer' | 'nightmare' | 'combat_exit';
  max_hp_before: number;
  max_hp_after: number;
  hp_before: number;
  hp_after: number;
}
