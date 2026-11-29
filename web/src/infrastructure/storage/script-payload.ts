import { inspectZstdFrame, type ZstdCodec } from './zstd-frame';

export const SCRIPT_SHARE_BYTES = 262_144;
export const SCRIPT_TOO_LARGE = 'This script is too large to share by link. Use Export script.';
const version = 1;
const headerSize = 33;
const frameErrors = {
  damaged: 'This script link contains damaged compressed data.',
  unknownSize: 'This script link contains an unsupported Zstandard frame.',
  limit: 'This script link exceeds the 256 KiB decompression limit.',
};

export async function encodeScriptPayload(
  source: Uint8Array<ArrayBuffer>,
  loadCodec: () => Promise<ZstdCodec>,
): Promise<Uint8Array<ArrayBuffer>> {
  if (source.length > SCRIPT_SHARE_BYTES) throw new Error(SCRIPT_TOO_LARGE);
  const codec = await loadCodec();
  const frame = codec.compress(source, 9);
  inspectZstdFrame(frame, SCRIPT_SHARE_BYTES, frameErrors, source.length);
  const digest = await crypto.subtle.digest('SHA-256', source);
  const output = new Uint8Array(headerSize + frame.length);
  output[0] = version;
  output.set(new Uint8Array(digest), 1);
  output.set(frame, headerSize);
  return output;
}

export async function decodeScriptPayload(
  payload: Uint8Array<ArrayBuffer>,
  loadCodec: () => Promise<ZstdCodec>,
): Promise<Uint8Array<ArrayBuffer>> {
  if (payload.length <= headerSize) throw new Error('This script link is incomplete.');
  if (payload[0] !== version) throw new Error('This script link uses an unsupported version.');
  const frame = payload.subarray(headerSize);
  const size = inspectZstdFrame(frame, SCRIPT_SHARE_BYTES, frameErrors);
  const codec = await loadCodec();
  let output: Uint8Array<ArrayBuffer>;
  try {
    output = codec.decompress(frame).slice();
  } catch {
    throw new Error(frameErrors.damaged);
  }
  if (output.length !== size) throw new Error(frameErrors.damaged);
  const digest = new Uint8Array(await crypto.subtle.digest('SHA-256', output));
  if (!digest.every((byte, i) => byte === payload[i + 1])) {
    throw new Error('This script link failed its checksum.');
  }
  return output;
}
