import { decodeContainer, encodeContainer } from './report-container';
import { decodeScriptPayload, encodeScriptPayload } from './script-payload';
import type { CodecRequest, CodecResponse } from './report-codec';

const loadCodec = async () => {
  const [codec, { default: wasmUrl }] = await Promise.all([
    import('@bokuweb/zstd-wasm'),
    import('@report-codec-wasm?url'),
  ]);
  await codec.init(wasmUrl);
  return codec;
};
self.onmessage = async ({ data }: MessageEvent<CodecRequest>) => {
  try {
    const bytes = new Uint8Array(data.buffer);
    const output =
      data.format === 'report'
        ? await (data.operation === 'encode' ? encodeContainer : decodeContainer)(bytes, loadCodec)
        : data.operation === 'encode'
          ? await encodeScriptPayload(
              bytes,
              loadCodec,
              data.format === 'short-script' ? 'short' : 'full',
            )
          : await decodeScriptPayload(bytes, loadCodec);
    self.postMessage({ id: data.id, buffer: output.buffer } satisfies CodecResponse, {
      transfer: [output.buffer],
    });
  } catch (error) {
    self.postMessage({
      id: data.id,
      error: error instanceof Error ? error.message : 'Compression operation failed.',
    } satisfies CodecResponse);
  }
};
