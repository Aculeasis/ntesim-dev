import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import {
  init,
  compress,
  decompress,
} from '../../cache/web/node_modules/@bokuweb/zstd-wasm/dist/common/index.node.js';
import { buildReference } from '../reference.ts';
import { SCRIPT_PRESETS } from '../src/domain/presets.ts';
import { copyShareLink, ShareLinkNotice } from '../src/features/import-export/ShareLinkNotice.tsx';
import { ToolsDialog } from '../src/features/import-export/ToolsDialog.tsx';
import { makeScriptLink, openScriptPayload } from '../src/features/import-export/script-share.ts';
import {
  readShareLink,
  shareUrl,
  SHARE_URL_LIMIT,
} from '../src/features/import-export/share-url.ts';
import {
  decodeScriptPayload,
  encodeScriptPayload,
  SCRIPT_SHARE_BYTES,
} from '../src/infrastructure/storage/script-payload.ts';

const base = 'https://studio.example/custom/path/';
await init();
const loadCodec = async () => ({ compress, decompress });
const codec = (format, operation, bytes) => {
  assert.equal(format, 'script');
  return (operation === 'encode' ? encodeScriptPayload : decodeScriptPayload)(bytes, loadCodec);
};

test('share URLs preserve the running Studio installation', () => {
  assert.equal(shareUrl('http://localhost:5173/', 't', 's5'), 'http://localhost:5173/#t/s5');
  assert.equal(
    shareUrl('https://studio.example/custom/path/?from=old#t/s5', 's', 'A_-0'),
    'https://studio.example/custom/path/#s/A_-0',
  );
  assert.deepEqual(readShareLink('https://studio.example/custom/path/#s/A_-0'), {
    kind: 'script',
    payload: 'A_-0',
  });
});

test('team links resolve selectable presets by their existing IDs', () => {
  for (const { id, source } of SCRIPT_PRESETS) {
    assert.deepEqual(readShareLink(shareUrl(base, 't', id)), { kind: 'team', id, source });
  }
  for (const id of ['', 'missing', 's5', 'nanally-blossom/extra', 'NANALLY-BLOSSOM']) {
    assert.throws(() => readShareLink(shareUrl(base, 't', id)), /Team list entry/);
  }
  assert.equal(readShareLink(`${base}#main-content`), null);
  assert.equal(readShareLink(base), null);
});

test('reference links use selectable catalog IDs even when filenames differ', () => {
  const script = { file: 'example.nte', id: 'public-team', selectable: true };
  const doc = '# Guide\n\n[Example](../presets/studio/example.nte)';
  const { content } = buildReference(doc, [script]);
  const link = content.find((n) => n.tag === 'p').children[0];
  assert.equal(link.tag, 'team');
  assert.equal(link.id, script.id);
  assert.throws(
    () => buildReference(doc, [{ ...script, selectable: false }]),
    /Unknown Studio team/,
  );
  assert.throws(
    () => buildReference('# Guide\n\n[Link](#missing)', []),
    /Unknown DSL reference anchor/,
  );
});

test('copying waits for clipboard confirmation and offers manual fallback', async () => {
  const link = shareUrl(base, 't', 'nanally-blossom');
  let complete;
  const pending = new Promise((resolve) => (complete = resolve));
  const copy = copyShareLink(link, {
    writeText: (value) => {
      assert.equal(value, link);
      return pending;
    },
  });
  assert.equal(await Promise.race([copy, 'pending']), 'pending');
  complete();
  assert.equal(await copy, null);
  assert.equal(await copyShareLink(link, { writeText: () => Promise.reject() }), link);
  assert.equal(await copyShareLink(Promise.resolve(link), null), link);
  await assert.rejects(copyShareLink(Promise.reject(new Error('too long')), null), /too long/);
});

test('Menu offers file actions and places Copy script link immediately below Save script', () => {
  const noop = () => {};
  const tools = renderToStaticMarkup(
    createElement(ToolsDialog, {
      onExport: noop,
      onCopyScript: noop,
      report: { available: false, busy: false },
      onClose: noop,
    }),
  );
  assert.match(tools, /id="import-btn"[^>]*>Load script<\/button>/);
  assert.match(tools, /id="import-report-btn"[^>]*>Load report<\/button>/);
  assert.match(
    tools,
    /id="export-script"[^>]*>Save script<\/button><button id="copy-script-link"[^>]*>Copy script link<\/button>/,
  );
  assert.match(tools, /Copy script link<\/button><button id="export-report-btn"[^>]*disabled/);
  assert.match(tools, />Save report /);
  assert.match(tools, /Run a simulation before saving a report/);
  assert.doesNotMatch(tools, /language-tool|Language reference|expand-config/);
  const notice = renderToStaticMarkup(
    createElement(ShareLinkNotice, {
      feedback: { message: 'Import failed', tone: 'error' },
      onDismiss: noop,
    }),
  );
  assert.match(notice, /data-tone="error"/);
  assert.match(notice, /role="alert">Import failed<\/p>/);
});

test('a script link preserves editorial text and accepts an empty source', async () => {
  for (const source of ['', '\ufeff# Ελληνικά 漢字 😀\r\nunfinished\t\r\n']) {
    const link = await makeScriptLink(base, source, codec);
    assert.match(link, /#s\/[A-Za-z0-9_-]+$/);
    assert.equal(await openScriptPayload(readShareLink(link).payload, undefined, codec), source);
  }
  await assert.rejects(makeScriptLink(base, '\ud800', codec), /invalid Unicode/);
});

test('script links enforce the exact full URL and UTF-8 limits', async () => {
  const source = 'é'.repeat(SCRIPT_SHARE_BYTES / 2);
  const link = await makeScriptLink(base, source, codec);
  assert.equal(await openScriptPayload(readShareLink(link).payload, undefined, codec), source);
  await assert.rejects(makeScriptLink(base, source + 'x', codec), /Save script/);

  const padded = base + 'a'.repeat(SHARE_URL_LIMIT - link.length);
  const atLimit = await makeScriptLink(padded, source, codec);
  assert.equal(atLimit.length, SHARE_URL_LIMIT);
  assert.doesNotThrow(() => readShareLink(atLimit));
  assert.throws(() => readShareLink(atLimit + 'A'), /too long/);
  await assert.rejects(makeScriptLink(padded + 'a', source, codec), /Save script/);
});

test('script links reject invalid encoding, unsupported envelopes and corrupted text', async () => {
  for (const payload of ['', 'a', 'a/a', 'YQ=', 'YR', 'y%']) {
    await assert.rejects(openScriptPayload(payload, undefined, codec), /Base64URL/);
  }
  const encoded = await encodeScriptPayload(new Uint8Array([0xff]), loadCodec);
  const payload = (bytes) => Buffer.from(bytes).toString('base64url');
  await assert.rejects(openScriptPayload(payload(encoded), undefined, codec), /invalid UTF-8/);
  await assert.rejects(
    openScriptPayload(payload(encoded.slice(0, 33)), undefined, codec),
    /incomplete/,
  );
  const unknown = encoded.slice();
  unknown[0] = 2;
  await assert.rejects(
    openScriptPayload(payload(unknown), undefined, codec),
    /unsupported version/,
  );
  const corrupt = encoded.slice();
  corrupt[1] ^= 1;
  await assert.rejects(openScriptPayload(payload(corrupt), undefined, codec), /checksum/);
  await assert.rejects(
    openScriptPayload(payload(encoded.slice(0, -1)), undefined, codec),
    /damaged/,
  );
});

test('frame limits are checked before loading the decompressor', async () => {
  const wrap = (frame) => {
    const bytes = new Uint8Array(33 + frame.length);
    bytes[0] = 1;
    bytes.set(frame, 33);
    return bytes;
  };
  const oversizedSource = compress(new Uint8Array(SCRIPT_SHARE_BYTES + 1), 9);
  const oversizedWindow = Uint8Array.of(0x28, 0xb5, 0x2f, 0xfd, 0x80, 0x48, 1, 0, 0, 0);
  for (const frame of [oversizedSource, oversizedWindow]) {
    await assert.rejects(
      decodeScriptPayload(wrap(frame), () =>
        assert.fail('codec loaded before checking the bounds'),
      ),
      /decompression limit/,
    );
  }
});
