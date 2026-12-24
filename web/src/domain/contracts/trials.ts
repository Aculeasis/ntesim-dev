import type { ScenarioRequest } from './scenario';
import type { EnergyGrant, ScenarioReport } from './report';
import type { Statistics } from '../reports/statistics';
import type { CompiledSourceProgram, PartyInspection, SourceLocation } from './script';
import type { SourceExecution, SourceOccurrence } from './source';
import type { TimeBasisPair } from './clocks';
export type { TimeBasisPair } from './clocks';

export const RATE_METRICS = ['dps', 'eps', 'granted_eps', 'hps', 'shp'] as const;
type Rates<T> = Record<(typeof RATE_METRICS)[number], TimeBasisPair<T>>;

export interface TrialSample extends Rates<number> {
  seed: number;
  damage: number;
  relative_elapsed_us: number;
  absolute_elapsed_us: number;
  hits: number;
  events: number;
}
export interface ActorAggregate {
  crit_overcap?: {
    eligible_hits: number;
    over_hits: number;
    damage_share: number;
    min_excess: number;
    mean_excess: number;
    max_excess: number;
  };
  mental_damage: Statistics;
  mental_dps: TimeBasisPair<Statistics>;
  dps: TimeBasisPair<Statistics>;
  slot: number;
  character_id: string;
  damage: Statistics;
  hits: Statistics;
  energy: Statistics;
  granted: Statistics;
  effective: Statistics;
  field: TimeBasisPair<Statistics> & {
    relative: Statistics;
    absolute: Statistics;
  };
  actions: Record<string, Statistics>;
  action_damage: Record<string, number>;
}
export interface DamageAggregate {
  dps: TimeBasisPair<Statistics>;
  actor_index: number;
  ability_id: string;
  effect_id: string;
  damage: Statistics;
  hits: Statistics;
}
export interface EnergyAggregate {
  actor_index: number;
  source: EnergyGrant['source'];
  kind: string;
  energy: Statistics;
  effective: Statistics;
  overflow: Statistics;
}
export interface TimelinePoint {
  time: number;
  dps: Statistics;
  cumulative: Statistics;
}
export interface TargetAggregate {
  target_index: number;
  damage: Statistics;
  dps: TimeBasisPair<Statistics>;
}
export interface ReactionAggregate extends Statistics {
  name: string;
}
export interface AggregateMetrics extends Rates<Statistics> {
  damage: Statistics;
  duration: Statistics;
  absolute_duration: Statistics;
  hits: Statistics;
  events: Statistics;
  gross_healing: Statistics;
  healing: Statistics;
  excess_healing: Statistics;
  shield_absorbed: Statistics;
}
export interface TrialAggregate {
  completed: number;
  requested: number;
  elapsed_ms: number;
  trials_per_second: number | null;
  metrics: AggregateMetrics;
  actors: ActorAggregate[];
  sources: DamageAggregate[];
  energy_sources: EnergyAggregate[];
  targets: TargetAggregate[];
  timeline: TimelinePoint[];
  bucket_seconds: number;
  quality: ScenarioReport['quality'];
  game_dps_computed: boolean;
  rotation_warnings?: ScenarioReport['rotation_warnings'];
  reactions: ReactionAggregate[];
}
export interface TrialSetup {
  party: PartyInspection;
  report: ScenarioReport;
  request: ScenarioRequest;
  compiled: CompiledSourceProgram;
  actionLocations: SourceLocation[];
  occurrences: SourceOccurrence[];
}
export interface TrialResult extends TrialSetup {
  samples: TrialSample[];
  trials: number;
  aggregate: TrialAggregate;
  warnings: string[];
  partial: boolean;
}

// Keep the first execution stable through progress updates and restoration.
// Select fields explicitly so untrusted bundle metadata cannot enter UI state.
export function trialSetup({
  compiled,
  party,
  request,
  report,
  occurrences,
  actionLocations,
}: TrialSetup): TrialSetup {
  return { compiled, party, request, report, occurrences, actionLocations };
}

export function firstExecution(result: TrialSetup): SourceExecution {
  return {
    source: result.compiled.input.source,
    request: result.request,
    report: result.report,
    action_locations: result.actionLocations,
    occurrences: result.occurrences,
    diagnostic: null,
    failure_context: null,
  };
}
