import type { ActorShieldState, ActorState, ScenarioReport } from './report';
import type { ExactFraction, Ratio } from './ratio';

export type BuffRecipient =
  | { type: 'self_actor' | 'active_actor' | 'team_all' }
  | { type: 'specific_actor'; target: number }
  | { type: 'specific_target'; target: string | number };

export type BuffDuration =
  { kind: 'permanent' } | { kind: 'timed'; duration_us: number; expires_at_us: number };

export type BuffRefreshPolicy =
  | { policy: 'reset' | 'independent' | 'independent_replace_earliest' | 'disallow' }
  | { policy: 'extend'; max_duration_us: number | null };

export interface BuffCatalogEntry {
  clock_basis: import('./clocks').ClockDomain;
  id: string;
  source: string;
  owner_actor: number;
  recipient: BuffRecipient;
  stacking_scope?: 'per_source' | 'shared';
  source_lifetime?: 'snapshot' | 'while_alive';
  semantic_tags?: string[];
  refresh_policy: BuffRefreshPolicy;
  max_stacks: number;
  decay_policy: 'all_at_once' | 'one_by_one';
  stat_modifiers: Record<string, Ratio>;
}

export interface ActiveBuffRef {
  instance_id: number;
  buff_def_id: number;
  stacks: number;
  duration: BuffDuration;
}

export interface BuffTimelineDiff {
  upsert?: ActiveBuffRef[];
  remove?: number[];
}

export interface ActorStateDelta {
  slot: number;
  character_id?: string;
  attack_mode?: ActorState['attack_mode'];
  hp?: number;
  hp_max?: number;
  energy?: number;
  energy_capacity?: number;
  active_shields?: ActorShieldState[];
  fireflies_stacks?: number;
  active_fireflies_stacks?: unknown[];
  energy_conserved?: boolean;
  initial_energy?: number;
  granted_energy?: number;
  spent_energy?: number;
  overflow_energy?: number;
  charge_remainder?: ExactFraction | null;
  cycle?: ActorState['cycle'] | null;
  resources?: Record<string, unknown>;
  fractional_resources?: Record<string, unknown>;
}

export const targetReasons = [
  'rose_pact',
  'nova',
  'talisman_boss',
  'linked',
  'remora',
  'stain',
  'broken',
  'boss',
  'non_boss',
  'below_half_hp',
  'at_least_half_hp',
  'at_most_forty_percent_hp',
] as const;
export type TargetReason =
  | (typeof targetReasons)[number]
  | { fang_thrust: { marked: number; single_damage_bonus: ExactFraction } }
  | { debuff: number };
export interface TargetCondition {
  against: { target_index: number; reason: TargetReason };
}

export interface WarrantTransition {
  warrant_single_after: { at_us: number; damage_bonus: ExactFraction };
}

/** Read-only attribution; modifier values are already stack totals. */
export interface EffectObservation {
  id: string;
  recipient: BuffRecipient;
  modifiers: Record<string, ExactFraction>;
  clock_basis: import('./clocks').ClockDomain;
  expires_at_us: number | null;
  buff_instance_id: number | null;
  condition:
    | 'warrant_owner'
    | 'warrant_single'
    | 'bit_game_front'
    | TargetCondition
    | WarrantTransition
    | null;
}

export interface CombatInspection {
  slot: number;
  atk: ExactFraction;
  defense: ExactFraction | null;
  crit_rate: ExactFraction;
  crit_damage_bonus: ExactFraction;
  damage_bonus: ExactFraction;
  weapon_element_bonus?: ExactFraction;
  /** Full Charge Efficiency when different from the actor's build. */
  charge_efficiency?: ExactFraction;
  counters?: Record<string, ExactFraction>;
  effects?: EffectObservation[];
}

export interface StateFrame {
  inspection?: CombatInspection[];
  timers?: { timer_def_id: number; expires_at_us: number }[] | null;
  time_us: number;
  boundary: { kind: 'initial' | 'final' } | { kind: 'event'; ordinal: number };
  active_actor_index: number;
  actors?: ActorStateDelta[];
  initial_cycle?: { current: number; capacity: number }[];
  targets?: ScenarioReport['final_target_states'];
  buffs?: ActiveBuffRef[] | null;
  buff_diff?: BuffTimelineDiff | null;
  stamina?: {
    current: ExactFraction;
    spent: ExactFraction;
    recovered: ExactFraction;
    recovery_ready_at_us: number;
  } | null;
  hits_end: number;
  healing_end: number;
  trace_end: number;
}
export interface HealingReceipt {
  time_us: number;
  source_actor_index: number;
  recipient_actor_index: number;
  base: ExactFraction;
  outgoing_bonus: ExactFraction;
  incoming_bonus: ExactFraction;
  gross: number;
  applied: number;
  excess: number;
  hp_before: number;
  hp_after: number;
}
