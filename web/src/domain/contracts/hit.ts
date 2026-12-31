import type { ExactFraction, NativeScalingStat, Ratio } from './scenario';
import type { ControlApplication } from './control';
import type { SwitchOrigin } from './effect-origin';
import type { BreakContribution } from './break';

export interface DamageCalculation {
  stat: ExactFraction;
  replacement_base: boolean;
  ratio: ExactFraction;
  bonus: Record<
    'total' | 'authored' | 'team' | 'character' | 'equipment' | 'reaction' | 'buffs',
    ExactFraction
  > | null;
  crit_factor: ExactFraction;
  defense_factor: ExactFraction | null;
  defense_ignore: ExactFraction;
  target_defense: ExactFraction;
  resistance_factor: ExactFraction | null;
  target_resistance: ExactFraction;
  resistance_reduction: ExactFraction;
  final_multiplier: ExactFraction;
  special_multiplier: ExactFraction;
}

export interface DamageInspection {
  seed: number;
  engine_source_sha256: string;
  combat_setup_sha256: string;
  absolute_elapsed_us: number;
  relative_elapsed_us: number;
  total_damage_exact: ExactFraction;
  hits: (Pick<
    HitReceipt,
    | 'time_us'
    | 'actor_index'
    | 'target_index'
    | 'metadata_id'
    | 'critical'
    | 'damage'
    | 'rounded_damage'
  > & {
    command_index: number | null;
    autonomous_event_index: number | null;
    calculation: DamageCalculation | null;
  })[];
}

export interface HitReceipt {
  cast_instance?: number;
  parent_hit_index?: number;
  autonomous_event_index?: number;
  control_applications?: ControlApplication[];
  switch_origin?: SwitchOrigin;
  break_contribution?: BreakContribution;

  command_index?: number;
  static_general_damage_bonus?: ExactFraction;
  static_element_damage_bonus?: ExactFraction;
  static_mental_damage_bonus?: ExactFraction;
  time_us: number;
  actor_index: number;
  target_index: number;
  scaling_stat?: NativeScalingStat;
  scaling_rate?: Ratio;
  metadata_id: number;
  energy_group_id?: string;
  non_crit_damage: ExactFraction;
  crit_damage: ExactFraction;
  crit_rate: Ratio;
  critical: boolean;
  damage: ExactFraction;
  rounded_damage: number | string;
  applied_hp_loss: number;
  crit_sample?: unknown;
}
