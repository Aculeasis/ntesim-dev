import { checksum, decodeCheckedFrame, inspectZstdFrame, type ZstdCodec } from './zstd-frame';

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
  const digest = await checksum(source);
  const output = new Uint8Array(headerSize + frame.length);
  output[0] = version;
  output.set(digest, 1);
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
  return decodeCheckedFrame(
    () => codec.decompress(frame).slice(),
    size,
    payload.subarray(1, headerSize),
    {
      damaged: frameErrors.damaged,
      checksum: 'This script link failed its checksum.',
    },
  );
}
