export interface ZstdCodec {
  compress(bytes: Uint8Array, level: number): Uint8Array;
  decompress(bytes: Uint8Array): Uint8Array;
}
// Parse the complete ordinary frame before calling the codec, which trusts FCS
// when allocating its fixed destination. Keep wide metadata as BigInt throughout.
export function inspectZstdFrame(
  frame: Uint8Array,
  limit: number,
  errors: Record<'damaged' | 'unknownSize' | 'limit', string>,
  expected?: number,
): number {
  const damaged = () => new Error(errors.damaged);
  let offset = 0;
  const read = (count: number): bigint => {
    if (offset + count > frame.length) throw damaged();
    let value = 0n;
    for (let i = 0; i < count; i++) value |= BigInt(frame[offset++]) << BigInt(i * 8);
    return value;
  };
  if (read(4) !== 0xfd2fb528n) throw damaged();
  const descriptor = Number(read(1));
  if (descriptor & 0x18 || descriptor & 3) throw damaged();
  const single = !!(descriptor & 0x20),
    flag = descriptor >>> 6;
  let window = 0n;
  if (!single) {
    const wd = Number(read(1)),
      base = 1n << BigInt(10 + (wd >>> 3));
    window = base + (base / 8n) * BigInt(wd & 7);
  }
  const sizeBytes = flag === 0 ? (single ? 1 : 0) : 1 << flag;
  if (!sizeBytes) throw new Error(errors.unknownSize);
  const contentSize = read(sizeBytes) + (flag === 1 ? 256n : 0n);
  if (single) window = contentSize;
  if (contentSize > BigInt(limit) || window > BigInt(limit)) throw new Error(errors.limit);
  if (expected !== undefined && contentSize !== BigInt(expected)) throw damaged();
  let last = false;
  while (!last) {
    const block = Number(read(3)),
      type = (block >>> 1) & 3,
      size = block >>> 3;
    last = !!(block & 1);
    if (type === 3 || size > 131072 || BigInt(size) > window) throw damaged();
    offset += type === 1 ? 1 : size;
    if (offset > frame.length) throw damaged();
  }
  if (descriptor & 4) read(4);
  if (offset !== frame.length) throw damaged();
  return Number(contentSize);
}

export async function checksum(bytes: Uint8Array) {
  return new Uint8Array(await crypto.subtle.digest('SHA-256', bytes as Uint8Array<ArrayBuffer>));
}

/** The caller must preflight the frame size and window before loading the codec. */
export async function decodeCheckedFrame(
  decompress: () => Uint8Array,
  size: number,
  expected: Uint8Array,
  errors: { damaged: string; checksum: string; decompress?: string },
): Promise<Uint8Array<ArrayBuffer>> {
  let decoded;
  try {
    decoded = decompress();
  } catch {
    throw new Error(errors.decompress ?? errors.damaged);
  }
  if (decoded.length !== size) throw new Error(errors.damaged);
  const hash = await checksum(decoded);
  if (!hash.every((byte, i) => byte === expected[i])) throw new Error(errors.checksum);
  return decoded as Uint8Array<ArrayBuffer>;
}
