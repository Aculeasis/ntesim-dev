import { tr } from '../../domain/locale';
import { runCodec } from '../../infrastructure/storage/report-codec';
import {
  SCRIPT_SHARE_BYTES,
  SCRIPT_TOO_LARGE,
  SHORT_TAGS,
  shortRoute,
  type ScriptLinkMode,
} from '../../infrastructure/storage/script-payload';
import { SHARE_URL_LIMIT, shareUrl, type ScriptRoute } from './share-url';

const utf8 = new TextDecoder('utf-8', { fatal: true, ignoreBOM: true });

function base64Url(bytes: Uint8Array): string {
  return btoa(String.fromCharCode(...bytes))
    .replaceAll('+', '-')
    .replaceAll('/', '_')
    .replace(/=+$/, '');
}

export async function makeScriptLink(
  currentUrl: string,
  source: string,
  mode: ScriptLinkMode,
  codec = runCodec,
) {
  if (source.length > SCRIPT_SHARE_BYTES) throw new Error(SCRIPT_TOO_LARGE);
  const bytes = new TextEncoder().encode(source);
  if (bytes.length > SCRIPT_SHARE_BYTES) throw new Error(SCRIPT_TOO_LARGE);
  if (utf8.decode(bytes) !== source)
    throw new Error(tr('The script contains invalid Unicode text.'));
  const encoded = await codec(mode === 'short' ? 'short-script' : 'script', 'encode', bytes);
  const route = shortRoute(encoded[0]) ?? 's';
  const base = shareUrl(currentUrl, route, '');
  const payload = route === 's' ? encoded : encoded.subarray(1);
  if (base.length + Math.ceil((payload.length * 4) / 3) > SHARE_URL_LIMIT) {
    throw new Error(SCRIPT_TOO_LARGE);
  }
  return base + base64Url(payload);
}

export async function openScriptPayload(
  { route, payload }: { route: ScriptRoute; payload: string },
  signal?: AbortSignal,
  codec = runCodec,
): Promise<string> {
  if (payload.length > SHARE_URL_LIMIT) throw new Error(tr('This script link is too long.'));
  const malformed = () => new Error(tr('This script link contains invalid Base64URL data.'));
  if (!/^[A-Za-z0-9_-]+$/.test(payload) || payload.length % 4 === 1) throw malformed();
  const raw = atob(payload.replaceAll('-', '+').replaceAll('_', '/'));
  const data = Uint8Array.from(raw, (char) => char.charCodeAt(0));
  if (base64Url(data) !== payload) throw malformed();
  const encoded = route === 's' ? data : Uint8Array.of(SHORT_TAGS[route], ...data);
  const bytes = await codec('script', 'decode', encoded, signal);
  try {
    return utf8.decode(bytes);
  } catch {
    throw new Error(tr('This script link contains invalid UTF-8 text.'));
  }
}
