import type { ExactFraction, SignedFraction } from './ratio';
import type { Ratio, Action, GearProc, StochasticCrit } from './scenario';
export interface StaticStats {
  base_atk: number;
  atk: Ratio;
  hp: number;
  base_hp?: number;
  hp_percent?: Ratio;
  hp_flat?: Ratio;
  def: number;
  base_def?: number;
  def_percent?: Ratio;
  def_flat?: Ratio;
  crit_rate: Ratio;
  crit_damage_bonus: Ratio;
  healing_bonus?: Ratio;
  shield_bonus?: Ratio;
  break_intensity?: Ratio;
  cycle_intensity?: Ratio;
  break_efficiency_multiplier?: Ratio;
  mental_damage_bonus?: Ratio;
  elemental_bonus: Ratio;
  damage_bonus?: Ratio;
  elemental_bonuses?: Partial<
    Record<'CHAOS' | 'COSMOS' | 'INCANTATION' | 'LAKSHANA' | 'NATURE' | 'PSYCHE', Ratio>
  >;
}
export interface BuildDecomposition {
  contributions: {
    source:
      | 'character'
      | 'weapon'
      | 'set'
      | 'authored'
      | 'character_passive'
      | 'weapon_passive'
      | 'base_override';
    attribute_id: string;
    amount: ExactFraction;
  }[];
  attributes: Record<string, ExactFraction>;
  atk: ExactFraction;
  hp: ExactFraction;
  defense: ExactFraction;
}
export interface ActorProjectionRequest {
  slot?: number;
  content_id: string;
  character_id: string;
  level: number;
  awakening?: number[];
  max_level?: number;
  weapon_id?: string;
  weapon_level?: number;
  weapon_max_level?: number;
  weapon_fons?: number;
  refinement: number;
  set_id?: string;
  set_count: number;
  base_overrides: { atk?: number; hp?: number; def?: number };
  additive_stats: Record<string, Ratio>;
}
export interface PublicAction {
  command: Action;
  advance_us: number;
}
export type EquipmentProjection =
  { status: 'supported'; gear_procs: GearProc[] } | { status: 'unsupported'; diagnostic: string };
export interface ActorProjection {
  decomposition: BuildDecomposition;
  evidence: unknown;
  static_stats: StaticStats;
  energy_capacity: number;
  charge_efficiency: Ratio;

  base: { atk: number; hp: number; def: number };
  unmodeled_attributes: Record<string, SignedFraction>;
  native_action_metadata: unknown;
  public_actions: Record<string, PublicAction>;
  equipment_projection: EquipmentProjection;
  stochastic_crit: StochasticCrit;
}
export type ActorProjector = (request: ActorProjectionRequest) => ActorProjection;
