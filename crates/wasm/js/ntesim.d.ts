export interface NtesimVersionInfo {
  version: string;
  engine_source_sha256: string;
  build_started_at: string;
  content_id: string;
  content_cutoff: string;
  status: string;
  game_dps_computed: boolean;
  adapter: string;
  target_arch: string;
  coverage_sha256: string;
  variants_sha256: string;
}

export interface WasmEnvironmentMetadata {
  adapter: string;
  target_arch: string;
  runtime_model: string;
  content_cutoff: string;
  parity_verified: boolean;
}

export interface WasmInvokeSuccessResponse<T = any> {
  status: "ok";
  action: string;
  environment: WasmEnvironmentMetadata;
  data: T;
}

/** Generic simulations accept bigint inputs. Unsafe integer outputs are decimal strings. */
export type WireInteger = number | string;
export interface SourceChunkRequest<Program = unknown> {
  compiled?: Program;
  program_key?: string;
  start_offset: number;
  count: number;
}

export interface SourceChunkMetadata<Execution> {
  first_execution: Execution | null;
  failure: Execution | null;
}

export interface BinarySourceChunk<Execution> extends SourceChunkMetadata<Execution> {
  observations_bin: Uint8Array;
}

export declare class NtesimWasm {
  static create(source: BufferSource | WebAssembly.Module): Promise<NtesimWasm>;
  static fromUrl(source: string | URL): Promise<NtesimWasm>;
  call<T = unknown>(fnName: string, payload?: unknown, json?: boolean): T;
  responseBytes(fnName: string, payload?: unknown, json?: boolean): Uint8Array;
  exportJson(fnName: string, payload?: unknown): string;

  version(): NtesimVersionInfo;
  buildStartedAt(): string;
  simulateRotation(fixture: any, rotation: string, seed?: number | bigint): any;
  simulateGame<T = any>(scenario: unknown): T;
  simulateGameBatch<T = any>(scenario: unknown, startSeed: number | bigint, count: number): T[];
  simulateGameProgram<T = any>(program: unknown): T;
  simulateGameProgramBatch<T = any>(
    program: unknown,
    startSeed: number | bigint,
    count: number,
  ): T[];
  runBatch(scenario: any, request: any): any;
  verifyTabular(cases?: any[]): any;
  enumerateCompositions(variantsCsv?: string): any;
  invoke<T = any>(action: string, payload: any): WasmInvokeSuccessResponse<T>;
  runSourceChunkBin<Execution = any>(
    payload: SourceChunkRequest,
    json?: boolean,
  ): BinarySourceChunk<Execution>;
  addSourceObservationsBin<Aggregate = any>(
    observationsBin: Uint8Array,
    elapsedMs: number,
    snapshot?: boolean,
    json?: boolean,
  ): Aggregate | null;
}

export declare function stringifyWasmInput(value: unknown): string;
declare global {
  var NtesimWasm: typeof import("./ntesim.js").NtesimWasm;
  var NtesimStringifyWasmInput: typeof stringifyWasmInput;
}
