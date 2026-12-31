import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createHash } from 'node:crypto';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import {
  init,
  compress,
  decompress,
} from '../../cache/web/node_modules/@bokuweb/zstd-wasm/dist/common/index.node.js';
import { packScript, unpackScript } from '../src/infrastructure/storage/script-binary.ts';
import { transitions } from '../src/infrastructure/storage/script-frequencies.ts';
import { scriptDictionary } from '../src/infrastructure/storage/script-dictionary.ts';
import { buildReference } from '../reference.ts';
import { SCRIPT_PRESETS } from '../src/domain/presets.ts';
import { formatScript, scriptTokens } from '../src/domain/script-format.ts';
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
  if (format === 'short-script') {
    assert.equal(operation, 'encode');
    return encodeScriptPayload(bytes, loadCodec, 'short');
  }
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
    route: 's',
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
      linkMode: 'short',
      onLinkMode: noop,
      onCopyScript: noop,
      report: { available: false, busy: false },
      onClose: noop,
    }),
  ).replace(/<svg.*?<\/svg>/g, '');
  assert.match(tools, /id="import-btn"[^>]*>Load script<\/button>/);
  assert.match(tools, /id="import-report-btn"[^>]*>Load report<\/button>/);
  assert.match(
    tools,
    /id="export-script"[^>]*>Save script<\/button><div class="script-link-row"><button id="copy-script-link"[^>]*>Copy script link<\/button>/,
  );
  assert.match(tools, /aria-label="Script link format"/);
  assert.match(tools, /role="menuitemradio" aria-checked="true"[^>]*>Short</);
  assert.match(tools, /role="menuitemradio" aria-checked="false"[^>]*>Full</);
  assert.match(tools, /<button id="export-report-btn"[^>]*disabled/);
  assert.match(tools, />Save report /);
  assert.match(tools, /Run a simulation before saving a report/);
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
    const link = await makeScriptLink(base, source, 'full', codec);
    assert.match(link, /#s\/[A-Za-z0-9_-]+$/);
    assert.equal(await openScriptPayload(readShareLink(link), undefined, codec), source);
  }
  await assert.rejects(makeScriptLink(base, '\ud800', 'full', codec), /invalid Unicode/);
});

test('script links enforce the exact full URL and UTF-8 limits', async () => {
  const source = 'é'.repeat(SCRIPT_SHARE_BYTES / 2);
  const link = await makeScriptLink(base, source, 'full', codec);
  assert.equal(await openScriptPayload(readShareLink(link), undefined, codec), source);
  await assert.rejects(makeScriptLink(base, source + 'x', 'full', codec), /Save script/);

  for (const [mode, text] of [
    ['full', source],
    ['short', SCRIPT_PRESETS[0].source],
  ]) {
    const url = await makeScriptLink(base, text, mode, codec);
    const padded = base + 'a'.repeat(SHARE_URL_LIMIT - url.length);
    const atLimit = await makeScriptLink(padded, text, mode, codec);
    assert.equal(atLimit.length, SHARE_URL_LIMIT);
    assert.doesNotThrow(() => readShareLink(atLimit));
    assert.throws(() => readShareLink(atLimit + 'A'), /too long/);
    await assert.rejects(makeScriptLink(padded + 'a', text, mode, codec), /Save script/);
  }
});

test('script links reject invalid encoding, unsupported envelopes and corrupted text', async () => {
  const open = (payload) => openScriptPayload({ route: 's', payload }, undefined, codec);
  for (const payload of ['', 'a', 'a/a', 'YQ=', 'YR', 'y%']) {
    await assert.rejects(open(payload), /Base64URL/);
  }
  const encoded = await encodeScriptPayload(new Uint8Array([0xff]), loadCodec);
  const payload = (bytes) => Buffer.from(bytes).toString('base64url');
  await assert.rejects(open(payload(encoded)), /invalid UTF-8/);
  await assert.rejects(open(payload(encoded.slice(0, 33))), /incomplete/);
  const unknown = encoded.slice();
  unknown[0] = 3;
  await assert.rejects(open(payload(unknown)), /unsupported version/);
  const corrupt = encoded.slice();
  corrupt[1] ^= 1;
  await assert.rejects(open(payload(corrupt)), /checksum/);
  await assert.rejects(open(payload(encoded.slice(0, -1))), /damaged/);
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

test('Short formatting keeps literals and disambiguates keys, operators and loop separators', () => {
  const format = (text) => formatScript(scriptTokens(text));
  const quoted = `"a # // \\"😀", 'x\\'y', "\n#two lines"`;
  assert.equal(format(quoted + '; # ignored'), quoted + ';\n');
  const source = `#@name="Title"\r\nmint char lvl =80/ 80 awakening=[1,3] talent=8 +params=[start_hp % =0.7500];
  active mint; // comment\rfor let i=0;i<2;i=i+1{if i%2==0&&!.mint.skill.ready{
   mint attack[hold=0001.20ms]:2,skill; }else if (true){wait(-1 + 2);}else{}}
   for k in 1..=4 {linko skill[sync="akane"];}`;
  const expected = `mint char lvl=80/80 awakening=[1,3] talent=8 +params=[start_hp%=0.7500];
active mint;

for let i = 0; i < 2; i = i + 1 {
  if i % 2 == 0 && !.mint.skill.ready { mint attack[hold=0001.20ms]:2, skill; }
  else if (true) { wait(-1 + 2); }
  else {}
}
for k in 1..=4 { linko skill[sync="akane"]; }
`;
  assert.equal(format(source), expected);
  assert.equal(format(expected), expected);
  assert.equal(format('# only\r// comments'), '');
  for (const bad of ['"unfinished #', '3.2.1', '123unknown', 'a & b']) {
    assert.throws(() => formatScript(bad), /Cannot read/);
  }
});

test('editor and Short share one layout while only the editor keeps comments', () => {
  const source = `#@name="Akane"
while 1{ if .akane.skill.ready {
       akane skill;
} if .blackbird.skill.ready{blackbird skill;wait(0);}
if .linko.skill.ready{ // on entry
 # sync
linko skill[sync="akane"]; # keep
}else{wait(1);} } // end`;
  const rotation = `while 1 {
  if .akane.skill.ready { akane skill; }
  if .blackbird.skill.ready { blackbird skill; wait(0); }`;
  const editor = `#@name="Akane"
${rotation}
  if .linko.skill.ready {  // on entry
    # sync
    linko skill[sync="akane"];  # keep
  } else { wait(1); }
}  // end
`;
  assert.equal(formatScript(source), editor);
  assert.equal(formatScript(editor), editor);
  const short = `${rotation}
  if .linko.skill.ready { linko skill[sync="akane"]; }
  else { wait(1); }
}
`;
  assert.equal(formatScript(scriptTokens(source)), short);
  assert.equal(formatScript(short), short);
});

test('formatting accounts for indentation when folding a block', () => {
  const action = 'linko burst[sync="akane,elyms,hathor"];';
  const header = 'if .linko.burst.ready && .linko.skill.ready {';
  assert.equal(formatScript(header + action + '}'), `${header} ${action} }\n`);
  const source = `while 1{${header}${action}}}`;
  assert.equal(
    formatScript(source),
    `while 1 {
  ${header}
    ${action}
  }
}
`,
  );
});

test('sent Full and Short links keep their meaning across catalog updates', async () => {
  for (const fragment of [
    's/AeIZKXPpqqd9Uul51BCM-C7FPmmsaPZCMWbkzMHQ9kV3KLUv_SAMYQAAbWludCBza2lsbDsK',
    's/AhOuiIjpWg',
    'b/E66IiOla',
  ]) {
    assert.equal(
      await openScriptPayload(readShareLink(base + '#' + fragment), undefined, codec),
      'mint skill;\n',
    );
  }
  const repeated = readShareLink(base + '#z/KLUv_SBlTQAAGBOutwEAP4EhVdRNRA');
  assert.equal(await openScriptPayload(repeated, undefined, codec), 'mint skill;\n'.repeat(100));
  const coded = readShareLink(base + '#c/A_WsdQ_hx96a-xkHABpQy_9B6eazCVItjf_y5w-xVOCSKqlg');
  assert.equal(
    await openScriptPayload(coded, undefined, codec),
    `let next_use = 001.50ms;
linko burst[sync="akane,elyms,blackbird"];
next_use = next_use + 001.50ms;
`,
  );
  await assert.rejects(openScriptPayload({ ...coded, route: 'b' }, undefined, codec), /checksum/);
  assert.equal(
    createHash('sha256').update(transitions).digest('hex'),
    'bbf1231c3de0b52e95a4c4ebb7aa69a7fc347cafe95d48d22aa19c3bfc37cb3b',
  );
  assert.equal(
    createHash('sha256').update(JSON.stringify(scriptDictionary())).digest('hex'),
    '035e5803d96d23dfb635836217ba383bf2401f3e2a1c1b0ed92d062def967876',
  );
});

test('Short preserves edited profiles and strips only comments and layout', async () => {
  for (const { source, id } of SCRIPT_PRESETS) {
    const edited = source.replace('seed=42', 'seed=137789') + '\n// private note';
    const link = await makeScriptLink(base, edited, 'short', codec);
    const share = readShareLink(link);
    assert.notEqual(share.route, 's');
    const restored = await openScriptPayload(share, undefined, codec);
    const formatted = formatScript(edited);
    assert.equal(formatScript(formatted), formatted, id);
    assert.deepEqual(formatted.match(/#.*/g), edited.match(/#.*/g), id);
    assert.ok(formatted.endsWith('// private note\n'), id);
    assert.equal(formatScript(scriptTokens(formatted)), restored, id);
    assert.equal(formatScript(restored), restored, id);
    assert.deepEqual(scriptTokens(restored), scriptTokens(edited), id);
    assert.doesNotMatch(restored, /#@name|private note/);
    assert.equal(await makeScriptLink(base, restored, 'short', codec), link);
    const { bytes, ranked } = packScript(scriptTokens(edited));
    const short = Buffer.from(share.payload, 'base64url');
    assert.equal(
      short.length,
      4 + Math.min(bytes.length, ranked().length, compress(bytes, 9).length),
      id,
    );
    const ordinary = compress(new TextEncoder().encode(restored), 9);
    assert.ok(
      link.length < base.length + 3 + Buffer.from(ordinary).toString('base64url').length,
      id,
    );
  }
});

test('Short preserves authored combat modifiers, exact expressions and zero overrides', async () => {
  const source = `#@name="Modifiers Ψ"
options stop=victory iteration=1 crit=fixed;
mint char lvl=80/80 awakening=0 talent=1;
mint add stats hp=100 attack_dmg%=0.20 skill_dmg%=0.30 burst_dmg%=0.40 summon_dmg%=0.15
  resist_pen%=0.25 anima_pen%=1/10 chaos_pen%=0.40 cosmos_pen%=0.15
  incantation_pen%=0 lakshana_pen%=0.30 psyche_pen%=0.05 mental_pen%=0;
mint add stats skill_dmg%=1/10;
target hp=10000000 def=0 resist%=0.20 mental%=0.30;
active mint; mint attack;
`;
  const link = await makeScriptLink(base, source, 'short', codec);
  const share = readShareLink(link);
  assert.match(share.route, /^[bcz]$/);
  const restored = await openScriptPayload(share, undefined, codec);
  assert.deepEqual(scriptTokens(restored), scriptTokens(source));
  assert.equal(restored, formatScript(scriptTokens(source)));
  assert.match(restored, /mental_pen%=0;/);
  assert.equal(await makeScriptLink(base, restored, 'short', codec), link);
});

test('Short bounds decimal and literal references in both binary encodings', () => {
  const decimals = Array.from({ length: 17 }, (_, i) => `00${i}.02300ms`);
  const names = Array.from({ length: 257 }, (_, i) => `script_var_${i}`);
  const words = [...decimals, ...names, '"# // 😀"', "'xiaozhen'", 'A'.repeat(130)];
  const tokens = [...words, ...words.toReversed()];
  const { bytes, ranked } = packScript(tokens);
  assert.deepEqual(unpackScript(bytes, SCRIPT_SHARE_BYTES), tokens);
  assert.deepEqual(unpackScript(ranked(), SCRIPT_SHARE_BYTES, true), tokens);
  const literal = packScript(['xy']);
  assert.throws(
    () => unpackScript(literal.ranked(), literal.bytes.length - 1, true),
    /decompression limit/,
  );
});

test('Short handles arbitrary tokens, quoted selections, exact times and repeated blocks', async () => {
  const block = `let remaining_time = 0012.400005s;
while remaining_time > 0 {
  linko burst[sync="mint,sakiri,zero"];
  linko skill[sync='xiaozhen'];
  remaining_time = remaining_time - 101001us;
}
`;
  for (const source of ['', block, block.repeat(200), '"# // 😀";\n', 'x'.repeat(16000) + ';\n']) {
    const link = await makeScriptLink(base, source, 'short', codec);
    const share = readShareLink(link);
    if (source.length > 10000) assert.equal(share.route, 'z');
    if (!source) assert.equal(share.route, 'b');
    assert.equal(await openScriptPayload(share, undefined, codec), source);
  }
});

test('Short validates the envelope, token stream and formatted size before opening', async () => {
  const never = () => assert.fail('unexpected decompression');
  const wrap = (bytes, tag = 2) => {
    const body = Uint8Array.of(tag, ...bytes);
    const digest = createHash('sha256').update(body).digest();
    return Uint8Array.of(...body, ...digest.subarray(0, 4));
  };
  for (const bytes of [[], [1, 0], [0, 0, 0], [1, 0, 1]]) {
    await assert.rejects(decodeScriptPayload(wrap(bytes, 0x42), never), /damaged/);
  }
  const broken = wrap([1]);
  broken[1] ^= 1;
  await assert.rejects(decodeScriptPayload(broken, never), /checksum/);
  for (const bytes of [
    [240],
    [247, 0x12],
    [247, 0xe0],
    [248, 0],
    [249, 255],
    [255, 2, 65],
    [255, 1, 255],
    [255, 0x81, 0, 65],
    [255, 0x80, 0x80, 0x80],
  ]) {
    await assert.rejects(decodeScriptPayload(wrap(bytes), never), /damaged/);
  }
  const frame = compress(new Uint8Array(SCRIPT_SHARE_BYTES + 1), 9);
  await assert.rejects(decodeScriptPayload(wrap(frame, 0x82), never), /decompression limit/);
  const target = scriptDictionary().findIndex(
    (tokens) => tokens[0] === 'target' && tokens.length > 20,
  );
  await assert.rejects(
    decodeScriptPayload(wrap(Array(3000).fill(target)), never),
    /decompression limit/,
  );
  await assert.rejects(makeScriptLink(base, '{'.repeat(450), 'short', codec), /too large/);
  await assert.rejects(makeScriptLink(base, 'linko skill[sync="', 'short', codec), /Try Full/);
});
