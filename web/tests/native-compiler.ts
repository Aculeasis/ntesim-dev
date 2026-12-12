import { wasmBytes } from './fixtures/wasm.ts';
import { NtesimWasm } from '../src/infrastructure/wasm/client';
import type { OptionValue } from '../src/domain/contracts/display';
const wasm = await NtesimWasm.create(wasmBytes);
export const projectActor = wasm.projectActor.bind(wasm);
export { wasm as engine };
export const compileNte = (
  source: string,
  options: { maxSteps?: number; maxActions?: number } = {},
) => wasm.compileScript(source, options);
export const editOptions = (source: string, changes: Record<string, OptionValue>) =>
  wasm.editOptions(source, changes);
export { getPresetSource } from '../src/domain/presets';
