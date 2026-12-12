import type { TrialSample } from '../../domain/contracts/trials';

// Independent Worker limits checked against both Rust endpoints by streaming_trials.
export const MAX_STEP_SIZE = 25;
export const MAX_CHUNK_SIZE = 50;

// The leading NTEOBS3 sample table is shared with the Rust aggregator.
export function decodeObservationSamples(bytes: Uint8Array): TrialSample[] {
  if (bytes.length < 12 || String.fromCharCode(...bytes.subarray(0, 8)) !== 'NTEOBS3\0')
    throw new Error('Invalid binary observation header.');
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const count = view.getUint32(8, true);
  if (count > MAX_CHUNK_SIZE) throw new Error('Invalid binary observation count.');
  let offset = 12;
  const integer = () => {
    const value = Number(view.getBigUint64(offset, true));
    offset += 8;
    if (!Number.isSafeInteger(value)) throw new Error('Unsafe binary sample integer.');
    return value;
  };
  const float = () => {
    const value = view.getFloat64(offset, true);
    offset += 8;
    return value;
  };
  const pair = () => {
    const flags = view.getUint8(offset++);
    if (flags > 3) throw new Error('Invalid binary sample time basis.');
    return {
      relative: flags & 1 ? float() : null,
      absolute: flags & 2 ? float() : null,
    };
  };
  return Array.from({ length: count }, () => ({
    seed: integer(),
    damage: float(),
    dps: pair(),
    eps: pair(),
    granted_eps: pair(),
    hps: pair(),
    shp: pair(),
    relative_elapsed_us: integer(),
    absolute_elapsed_us: integer(),
    hits: float(),
    events: float(),
  }));
}
