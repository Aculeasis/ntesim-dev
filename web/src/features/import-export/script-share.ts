import { tr } from '../../domain/locale';
import { runCodec } from '../../infrastructure/storage/report-codec';
import { SCRIPT_SHARE_BYTES, SCRIPT_TOO_LARGE } from '../../infrastructure/storage/script-payload';
import { SHARE_URL_LIMIT, shareUrl } from './share-url';

const utf8 = new TextDecoder('utf-8', { fatal: true, ignoreBOM: true });

function base64Url(bytes: Uint8Array): string {
  return btoa(String.fromCharCode(...bytes))
    .replaceAll('+', '-')
    .replaceAll('/', '_')
    .replace(/=+$/, '');
}

export async function makeScriptLink(currentUrl: string, source: string, codec = runCodec) {
  if (source.length > SCRIPT_SHARE_BYTES) throw new Error(SCRIPT_TOO_LARGE);
  const bytes = new TextEncoder().encode(source);
  if (bytes.length > SCRIPT_SHARE_BYTES) throw new Error(SCRIPT_TOO_LARGE);
  if (utf8.decode(bytes) !== source)
    throw new Error(tr('The script contains invalid Unicode text.'));
  const encoded = await codec('script', 'encode', bytes);
  const base = shareUrl(currentUrl, 's', '');
  if (base.length + Math.ceil((encoded.length * 4) / 3) > SHARE_URL_LIMIT) {
    throw new Error(SCRIPT_TOO_LARGE);
  }
  return base + base64Url(encoded);
}

export async function openScriptPayload(
  payload: string,
  signal?: AbortSignal,
  codec = runCodec,
): Promise<string> {
  if (payload.length > SHARE_URL_LIMIT) throw new Error(tr('This script link is too long.'));
  const malformed = () => new Error(tr('This script link contains invalid Base64URL data.'));
  if (!/^[A-Za-z0-9_-]+$/.test(payload) || payload.length % 4 === 1) throw malformed();
  const raw = atob(payload.replaceAll('-', '+').replaceAll('_', '/'));
  const encoded = Uint8Array.from(raw, (char) => char.charCodeAt(0));
  if (base64Url(encoded) !== payload) throw malformed();
  const bytes = await codec('script', 'decode', encoded, signal);
  try {
    return utf8.decode(bytes);
  } catch {
    throw new Error(tr('This script link contains invalid UTF-8 text.'));
  }
}
