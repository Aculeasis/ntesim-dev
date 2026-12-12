import { readFileSync } from 'node:fs';

export const wasmBytes = readFileSync(
  new URL('../../../target/wasm-bindgen/ntesim_wasm_bg.wasm', import.meta.url),
);
