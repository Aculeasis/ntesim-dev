import type { ScenarioProgramRequest, ScenarioRequest } from '../../domain/contracts/scenario';
import type { ScenarioReport } from '../../domain/contracts/report';
import type { TrialAggregate, TrialSample } from '../../domain/contracts/trials';
import type {
  SourceExecution,
  SourceSampleRequest,
  SourceTrialUpdate,
} from '../../domain/contracts/source';
import type { CompiledSourceProgram } from '../../domain/contracts/script';
import type { ActorProjectionRequest, ActorProjection } from '../../domain/contracts/build';
import type {
  NtesimWasm as Runtime,
  NtesimVersionInfo,
  SourceChunkRequest,
  WireInteger,
} from '../../../../crates/wasm/js/ntesim.js';
import '../../../../target/wasm-bindgen/bindings.js';
import '../../../../crates/wasm/js/lossless-json.js';
import '../../../../crates/wasm/js/wire.js';
import '../../../../crates/wasm/js/runtime.js';
import type { CompiledConfig, OptionValue } from '../../domain/contracts/display';
import { throwDiagnostics, type SourceResponse } from './script';
import type {
  CharacterBuild,
  WeaponChoices,
  InspectionResponse,
  ScriptDiagnostic,
  SourceCompileResponse,
} from '../../domain/contracts/script';

type OutputSeed<S> = S extends number ? number : WireInteger;
export type WasmVersionInfo = NtesimVersionInfo;
export type ChunkRequest = SourceChunkRequest<CompiledSourceProgram>;

export function stringifyWasmInput(value: unknown): string {
  return globalThis.NtesimStringifyWasmInput(value);
}

/** Presentation adapter over the shared generated-bindings client. */
export class NtesimWasm {
  private constructor(private runtime: Runtime) {}
  static async create(source: BufferSource | WebAssembly.Module) {
    return new NtesimWasm(await globalThis.NtesimWasm.create(source));
  }
  static async fromUrl(source: string | URL) {
    return new NtesimWasm(await globalThis.NtesimWasm.fromUrl(source));
  }
  call(name: string, payload: unknown = null, json = false): unknown {
    return this.runtime.call(name, payload, json);
  }
  simulateGame<S extends number | bigint>(request: ScenarioRequest<S>) {
    return this.runtime.simulateGame<ScenarioReport<OutputSeed<S>>>(request);
  }
  simulateGameProgram<S extends number | bigint>(request: ScenarioProgramRequest<S>) {
    return this.runtime.simulateGameProgram<ScenarioReport<OutputSeed<S>>>(request);
  }
  // Even a safe start seed can cross the safe integer boundary within a batch.
  simulateGameBatch(
    scenario: ScenarioRequest<number | bigint>,
    startSeed: number | bigint,
    count: number,
  ) {
    return this.runtime.simulateGameBatch<ScenarioReport<WireInteger>>(scenario, startSeed, count);
  }
  simulateGameProgramBatch(
    program: ScenarioProgramRequest<number | bigint>,
    startSeed: number | bigint,
    count: number,
  ) {
    return this.runtime.simulateGameProgramBatch<ScenarioReport<WireInteger>>(
      program,
      startSeed,
      count,
    );
  }
  version(): WasmVersionInfo {
    return this.runtime.version();
  }
  buildStartedAt(): string {
    return this.runtime.buildStartedAt();
  }
  projectActor(request: ActorProjectionRequest): ActorProjection {
    return this.invoke<ActorProjection>('actor_projection', request).data;
  }
  compileSource(
    source: string,
    limits: { maxSteps?: number; maxActions?: number } = {},
  ): SourceCompileResponse {
    return this.invoke<SourceCompileResponse>('compile_source', { source, limits }).data;
  }
  inspectScript(source: string): InspectionResponse {
    return this.invoke<InspectionResponse>('inspect_script', { source }).data;
  }
  startSourceTrials(compiled: CompiledSourceProgram): void {
    this.invoke('start_source_trials', compiled);
  }
  resumeSourceTrials(compiled: CompiledSourceProgram, samples: TrialSample[]): SourceTrialUpdate {
    return this.invoke<SourceTrialUpdate>('resume_source_trials', { compiled, samples }).data;
  }
  snapshotSourceTrials(elapsedMs: number): TrialAggregate {
    return this.invoke<TrialAggregate>('snapshot_source_trials', elapsedMs).data;
  }
  stepSourceTrials(offset: number, count: number): SourceTrialUpdate {
    return this.invoke<SourceTrialUpdate>('step_source_trials', { offset, count }).data;
  }
  runSourceSample(payload: SourceSampleRequest): SourceExecution {
    return this.invoke<SourceExecution>('run_source_sample', payload).data;
  }
  compileScript(
    source: string,
    limits: { maxSteps?: number; maxActions?: number } = {},
  ): CompiledConfig {
    const response = this.invoke<SourceResponse>('compile_script', { source, limits }).data;
    throwDiagnostics(response.diagnostics);
    if (!response.compiled) throw new Error('Missing compiled source response.');
    return response.compiled;
  }
  validateScript(source: string): ScriptDiagnostic[] {
    return this.invoke<ScriptDiagnostic[]>('validate_script', { source }).data;
  }
  editOptions(source: string, changes: Record<string, OptionValue>): string {
    return this.edit('edit_script_options', source, changes);
  }
  weaponChoices(source: string, slot: number): WeaponChoices {
    const { choices, diagnostics } = this.invoke<{
      choices: WeaponChoices | null;
      diagnostics: ScriptDiagnostic[];
    }>('weapon_choices', { source, slot }).data;
    throwDiagnostics(diagnostics);
    if (!choices) throw new Error('Missing weapon choices.');
    return choices;
  }
  editBuild(source: string, changes: CharacterBuild): string {
    return this.edit('edit_character_build', source, changes);
  }
  private edit(
    command: 'edit_script_options' | 'edit_character_build',
    source: string,
    changes: CharacterBuild | Record<string, OptionValue>,
  ): string {
    const response = this.invoke<{
      source: string | null;
      diagnostics: ScriptDiagnostic[];
    }>(command, { source, changes }).data;
    throwDiagnostics(response.diagnostics);
    if (response.source === null) throw new Error('Missing edited source response.');
    return response.source;
  }
  parseOptionInput(name: string, text: string): OptionValue {
    return this.invoke<OptionValue>('parse_option_input', { name, text }).data;
  }
  simulateRotation(fixture: unknown, rotation: string, seed?: number | bigint) {
    return this.runtime.simulateRotation(fixture, rotation, seed);
  }
  runBatch(scenario: unknown, request: unknown) {
    return this.runtime.runBatch(scenario, request);
  }
  verifyTabular(cases?: unknown[]) {
    return this.runtime.verifyTabular(cases);
  }
  enumerateCompositions(variantsCsv?: string) {
    return this.runtime.enumerateCompositions(variantsCsv);
  }
  invoke<T = unknown>(action: string, payload: unknown) {
    return this.runtime.invoke<T>(action, payload);
  }
  runSourceChunkBin(payload: ChunkRequest) {
    return this.runtime.runSourceChunkBin<SourceExecution>(payload);
  }
  addSourceObservationsBin(observationsBin: Uint8Array, elapsedMs: number, snapshot = false) {
    return this.runtime.addSourceObservationsBin<TrialAggregate>(
      observationsBin,
      elapsedMs,
      snapshot,
    );
  }
}
