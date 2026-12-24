import '../../../../crates/wasm/js/lossless-json.js';

function losslessJson() {
  const api = globalThis.NtesimLosslessJson;
  if (!api) throw new Error('Shared lossless JSON parser failed to initialize.');
  return api;
}

export function parseLosslessJson(text: string): unknown {
  return losslessJson().parseLosslessJson(text);
}

export function stringifyLosslessJson(value: object, space?: number) {
  return losslessJson().stringifyLosslessJson(value, space);
}
