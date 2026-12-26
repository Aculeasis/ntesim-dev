import { formatScript, scriptTokens } from '../../domain/script-format';
import { packScript, unpackScript } from './script-binary';
import { checksum, decodeCheckedFrame, inspectZstdFrame, type ZstdCodec } from './zstd-frame';

export type ScriptLinkMode = 'full' | 'short';
export const SCRIPT_SHARE_BYTES = 262_144;
export const SCRIPT_TOO_LARGE = 'This script is too large to share by link. Use Save script.';
const full = 1;
export const SHORT_TAGS = { b: 2, c: 0x42, z: 0x82 } as const;
const routes = Object.keys(SHORT_TAGS) as (keyof typeof SHORT_TAGS)[];
const headerSize = 33,
  checkSize = 4;
const incomplete = 'This script link is incomplete.';
const failedCheck = 'This script link failed its checksum.';
const frameErrors = {
  damaged: 'This script link contains damaged compressed data.',
  unknownSize: 'This script link contains an unsupported Zstandard frame.',
  limit: 'This script link exceeds the 256 KiB decompression limit.',
};

export function shortRoute(tag: number) {
  return routes.find((route) => SHORT_TAGS[route] === tag);
}

function formattedBytes(tokens: string[]) {
  const text = formatScript(tokens);
  const bytes = new TextEncoder().encode(text);
  if (bytes.length > SCRIPT_SHARE_BYTES) throw new Error(SCRIPT_TOO_LARGE);
  return bytes;
}

export async function encodeScriptPayload(
  source: Uint8Array<ArrayBuffer>,
  loadCodec: () => Promise<ZstdCodec>,
  mode: ScriptLinkMode = 'full',
): Promise<Uint8Array<ArrayBuffer>> {
  if (source.length > SCRIPT_SHARE_BYTES) throw new Error(SCRIPT_TOO_LARGE);
  if (mode === 'short') {
    let tokens: string[];
    try {
      tokens = scriptTokens(new TextDecoder('utf-8', { fatal: true }).decode(source));
      formattedBytes(tokens);
    } catch (error) {
      if (error instanceof Error) throw new Error(error.message + ' Try Full.');
      throw error;
    }
    const { bytes, ranked } = packScript(tokens);
    if (bytes.length > SCRIPT_SHARE_BYTES) throw new Error(SCRIPT_TOO_LARGE);
    const frame = (await loadCodec()).compress(bytes, 9);
    const candidates = { b: bytes, c: ranked(), z: frame };
    const route = routes.reduce((a, b) => (candidates[a].length <= candidates[b].length ? a : b));
    const body = candidates[route];
    if (route === 'z') inspectZstdFrame(frame, SCRIPT_SHARE_BYTES, frameErrors, bytes.length);
    const output = new Uint8Array(1 + body.length + checkSize);
    output[0] = SHORT_TAGS[route];
    output.set(body, 1);
    const digest = await checksum(output.subarray(0, -checkSize));
    output.set(digest.subarray(0, checkSize), 1 + body.length);
    return output;
  }
  const codec = await loadCodec();
  const frame = codec.compress(source, 9);
  inspectZstdFrame(frame, SCRIPT_SHARE_BYTES, frameErrors, source.length);
  const digest = await checksum(source);
  const output = new Uint8Array(headerSize + frame.length);
  output[0] = full;
  output.set(digest, 1);
  output.set(frame, headerSize);
  return output;
}

async function decodeShort(payload: Uint8Array<ArrayBuffer>, loadCodec: () => Promise<ZstdCodec>) {
  if (payload.length < 1 + checkSize) throw new Error(incomplete);
  const digest = await checksum(payload.subarray(0, -checkSize));
  if (!payload.subarray(-checkSize).every((byte, i) => byte === digest[i]))
    throw new Error(failedCheck);
  let packed = payload.subarray(1, -checkSize);
  if (payload[0] === SHORT_TAGS.z) {
    const size = inspectZstdFrame(packed, SCRIPT_SHARE_BYTES, frameErrors);
    const codec = await loadCodec();
    try {
      packed = codec.decompress(packed).slice();
      if (packed.length !== size) throw new Error();
    } catch {
      throw new Error(frameErrors.damaged);
    }
  }
  return formattedBytes(unpackScript(packed, SCRIPT_SHARE_BYTES, payload[0] === SHORT_TAGS.c));
}

export async function decodeScriptPayload(
  payload: Uint8Array<ArrayBuffer>,
  loadCodec: () => Promise<ZstdCodec>,
): Promise<Uint8Array<ArrayBuffer>> {
  if (shortRoute(payload[0])) return decodeShort(payload, loadCodec);
  if (payload.length <= headerSize) throw new Error(incomplete);
  if (payload[0] !== full) throw new Error('This script link uses an unsupported version.');
  const frame = payload.subarray(headerSize);
  const size = inspectZstdFrame(frame, SCRIPT_SHARE_BYTES, frameErrors);
  const codec = await loadCodec();
  return decodeCheckedFrame(
    () => codec.decompress(frame).slice(),
    size,
    payload.subarray(1, headerSize),
    { damaged: frameErrors.damaged, checksum: failedCheck },
  );
}
