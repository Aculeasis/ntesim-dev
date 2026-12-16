import type { Ratio } from './ratio';

export type NativeScalingStat =
  'atk' | 'base_atk' | 'def' | 'hp' | { mixed: { atk: Ratio; def: Ratio; hp: Ratio } };

export interface InvokeAction {
  kind: 'invoke_ability';
  timestamp_us: number;
  actor_index: number;
  ability_id: string;
  array_index: number;
  damage_effect_id: string;
  atk_rate: Ratio;
  scaling_stat?: NativeScalingStat;
  energy_cost: number;
  recovery_us: number;
  cooldown_us: number;
  hit_delay_us: number;
}

export type PlayerInput = 'special' | 'dash' | 'arc' | 'jump';

export type Action =
  | InvokeAction
  | {
      kind: 'player_input';
      timestamp_us: number;
      actor_index: number;
      input: PlayerInput;
      /** Older serialized requests omit this flag; the runner treats omission as false. */
      critical_success?: boolean;
    }
  | { kind: 'switch_actor'; timestamp_us: number; target_actor_index: number; cooldown_us: number }
  | { kind: 'set_menacing_gaze'; timestamp_us: number; actor_index: number; stacks: number }
  | { kind: 'set_cycle_energy'; timestamp_us: number; actor_index: number; energy: number }
  | { kind: 'target_gauge'; timestamp_us: number; target_index: number; gauge: Ratio }
  | { kind: 'wait'; timestamp_us: number; duration_us: number };
