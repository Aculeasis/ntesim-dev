import type { ExactFraction } from './ratio';
import type { Ratio } from './scenario';
export interface StaticStats {
  combat_modifiers?: {
    attack_damage_bonus: Ratio;
    skill_damage_bonus: Ratio;
    burst_damage_bonus: Ratio;
    summon_damage_bonus: Ratio;
    resistance_penetration: Ratio;
    channel_penetration: Partial<
      Record<
        'CHAOS' | 'COSMOS' | 'INCANTATION' | 'LAKSHANA' | 'NATURE' | 'PSYCHE' | 'MENTAL',
        Ratio
      >
    >;
  };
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
      | 'puka'
      | 'party'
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
