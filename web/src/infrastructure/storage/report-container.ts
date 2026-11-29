import { checkReportFileSize, checkReportJsonSize, REPORT_JSON_LIMIT } from './report-limits';

import { inspectZstdFrame, type ZstdCodec } from './zstd-frame';

const signature = new TextEncoder().encode('NTESIMRP');
export const isReportContainer = (bytes: Uint8Array) =>
  signature.every((byte, i) => bytes[i] === byte);

const reportFrameErrors = {
  damaged: 'Damaged compressed report container or Zstandard frame.',
  unknownSize: 'Unsupported Zstandard frame: a known decoded size is required.',
  limit: 'Report decoded size or Zstandard window exceeds the 100 MB limit.',
};
const damaged = () => new Error(reportFrameErrors.damaged);

export function preflightFrame(frame: Uint8Array, expected: number, limit = REPORT_JSON_LIMIT) {
  checkReportJsonSize(expected, limit);
  inspectZstdFrame(frame, limit, reportFrameErrors, expected);
}

export async function encodeContainer(
  json: Uint8Array,
  loadCodec: () => Promise<ZstdCodec>,
  limit = REPORT_JSON_LIMIT,
): Promise<Uint8Array<ArrayBuffer>> {
  checkReportJsonSize(json.length, limit);
  const hash = new Uint8Array(
    await crypto.subtle.digest('SHA-256', json as Uint8Array<ArrayBuffer>),
  );
  const codec = await loadCodec(),
    frame = codec.compress(json, 9);
  preflightFrame(frame, json.length, limit);
  checkReportFileSize(48 + frame.length);
  const output = new Uint8Array(48 + frame.length);
  output.set(signature);
  output[8] = 1;
  output[9] = 1;
  new DataView(output.buffer).setUint32(12, json.length, true);
  output.set(hash, 16);
  output.set(frame, 48);
  return output;
}

export async function decodeContainer(
  bytes: Uint8Array,
  loadCodec: () => Promise<ZstdCodec>,
  limit = REPORT_JSON_LIMIT,
): Promise<Uint8Array<ArrayBuffer>> {
  checkReportFileSize(bytes.length);
  if (bytes.length < 49 || !isReportContainer(bytes)) throw damaged();
  if (bytes[8] !== 1 || bytes[9] !== 1)
    throw new Error('Unsupported compressed report version or codec.');
  if (bytes[10] || bytes[11]) throw new Error('Unsupported compressed report flags.');
  const size = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength).getUint32(12, true);
  checkReportJsonSize(size, limit);
  const frame = bytes.subarray(48);
  preflightFrame(frame, size, limit);
  const codec = await loadCodec();
  let decoded: Uint8Array;
  try {
    decoded = codec.decompress(frame);
  } catch {
    throw new Error('Damaged Zstandard data or decoded output exceeds its declared capacity.');
  }
  if (decoded.length !== size) throw damaged();
  const hash = new Uint8Array(
    await crypto.subtle.digest('SHA-256', decoded as Uint8Array<ArrayBuffer>),
  );
  if (!hash.every((byte, i) => byte === bytes[16 + i]))
    throw new Error('Damaged report: SHA-256 checksum mismatch.');
  return decoded as Uint8Array<ArrayBuffer>;
}
