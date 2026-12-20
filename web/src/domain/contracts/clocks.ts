export const CLOCK_CONTRACT = 'relative-combat-v1' as const;
export const TIMER_POLICY = 'paused-world-v1' as const;

export interface TimeBasisPair<T> {
  relative: T | null;
  absolute: T | null;
}

export type TimeBasis = keyof TimeBasisPair<unknown>;

export interface PauseOwner {
  owner: number;
  generation: number;
}
export interface TimerPause {
  owner: PauseOwner;
  kind: 'cinematic' | 'active_stop';
  start_absolute_us: number;
  end_absolute_us: number;
}
export type ClockDomain =
  | { kind: 'absolute' | 'world' | 'object_lifetime' }
  | { kind: 'autonomous_activity'; advance_during_active_stop: boolean }
  | { kind: 'replay_action' | 'continuing_action'; context: PauseOwner }
  | { kind: 'action'; context: PauseOwner; advance_during_active_stop: boolean };

export interface InputTimeSource {
  occurrence_index: number;
  loc: import('./script').SourceLocation;
}

export interface InputTimeContext {
  start_us: number;
  end_us: number;
  actor_index: number;
  source: InputTimeSource;
  context:
    | { kind: 'action' | 'wait' | 'wait_until'; command_index: number }
    | { kind: 'energy'; required: number }
    | { kind: 'input_delay' };
}

interface InputTimeOwner {
  actor_index: number;
  cause:
    | 'action_recovery'
    | 'switch_recovery'
    | 'authored_wait'
    | 'wait_until'
    | 'energy_gate'
    | 'input_delay'
    | 'script_exhaustion'
    | 'idle';
}
type InputTimeTotal = InputTimeOwner & { duration_us: number };

export interface InputTimeLedger {
  intervals: (InputTimeTotal & {
    start_us: number;
    end_us: number;
    command_index: number | null;
    source: InputTimeSource | null;
    energy: { required: number; available: number } | null;
  })[];
  totals: InputTimeTotal[];
  warnings: (InputTimeOwner & {
    episodes: number;
    total_duration_us: number;
    longest_duration_us: number;
    first_start_us: number;
  })[];
}
