import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { closeSync, openSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { parseLosslessJson } from '../../src/infrastructure/storage/lossless-json';

const cli = fileURLToPath(
  new URL(
    `../../../target/debug/ntesim${process.platform === 'win32' ? '.exe' : ''}`,
    import.meta.url,
  ),
);

// Keep large suites and calibration reports off the subprocess pipe.
export function nativeJson(args: string[], expectedStatus = 0, output?: string) {
  const fd = output ? openSync(output, 'w') : undefined;
  try {
    const result = spawnSync(cli, args, {
      encoding: 'utf8',
      timeout: 60000,
      maxBuffer: 32 * 1024 * 1024,
      stdio: ['ignore', fd ?? 'pipe', 'pipe'],
    });
    assert.ifError(result.error);
    assert.equal(
      result.status,
      expectedStatus,
      `${args.join(' ')}: ${result.stderr || output || result.stdout}`,
    );
    return parseLosslessJson(output ? readFileSync(output, 'utf8') : result.stdout);
  } finally {
    if (fd !== undefined) closeSync(fd);
  }
}
