import type { ScenarioRequest } from './scenario';
import type { ScenarioReport } from './report';
import type { CompiledSourceProgram, ScriptDiagnostic, SourceLocation } from './script';
import type { TrialSample } from './trials';

export interface SourceOccurrence {
  index: number;
  loc: SourceLocation;
  kind:
    | 'action'
    | 'set_menacing_gaze'
    | 'set_cycle_energy'
    | 'target_gauge'
    | 'wait'
    | 'wait_until'
    | 'delay'
    | 'wait_for_energy';
  started_us: number;
  completed_us: number | null;
  command_indices: number[];
  action_window?: 'attack' | 'hold' | 'jump' | 'dash' | 'swap';
}
export interface SourceFailureContext {
  occurrence_index: number;
  command_index: number | null;
}
export interface SourceExecution {
  source: string;
  request: ScenarioRequest;
  report: ScenarioReport;
  action_locations: SourceLocation[];
  incoming_damage_locations?: SourceLocation[];
  occurrences: SourceOccurrence[];
  diagnostic: ScriptDiagnostic | null;
  failure_context: SourceFailureContext | null;
}
export interface SourceTrialUpdate {
  first_execution: SourceExecution | null;
  samples_delta: TrialSample[];
  failure: SourceExecution | null;
}
export interface SourceSampleRequest {
  compiled: CompiledSourceProgram;
  seed: number;
}
export interface FailedSourceTrial {
  compiled: CompiledSourceProgram;
  execution: SourceExecution;
}
