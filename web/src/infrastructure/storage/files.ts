import { msg } from '../../domain/locale';
import { normalizeSource } from './config';
import { loadEngine } from '../wasm/load';
import type { NtesimWasm } from '../wasm/client';
import { parseLosslessJson, stringifyLosslessJson } from './lossless-json';
import { trialSetup, type TrialResult } from '../../domain/contracts/trials';
import type { FailedSourceTrial } from '../../domain/contracts/source';
import { english } from '../../domain/localization';
import { SCRIPT_FILE_LIMIT, checkReportFileSize, checkReportJsonSize } from './report-limits';
import { isReportContainer } from './report-container';
import { extractPngReport, isPng } from './report-png';
import { reportCodec } from './report-codec';
import { validateReportBundle } from './report-validation';

export interface ImportedReportBundle {
  source: string;
  result: TrialResult;
  failure: string | null;
  failedTrial: FailedSourceTrial | null;
  cancelled: boolean;
}

function documentObject(value: unknown) {
  return value && typeof value === 'object' && !Array.isArray(value)
    ? (value as Record<string, unknown>)
    : undefined;
}

function trialSource(value?: Record<string, unknown>) {
  const execution = value?.schema_version === 1 && documentObject(value.execution);
  return execution && typeof execution.source === 'string' ? execution.source : undefined;
}

export async function importFile(file: Pick<File, 'size' | 'name' | 'text'>): Promise<string> {
  if (file.size > SCRIPT_FILE_LIMIT) throw new Error(msg('Script file exceeds 50 MB.'));
  const text = await file.text();
  if (!file.name.toLowerCase().endsWith('.json')) return text;

  const value = documentObject(parseLosslessJson(text));
  if (typeof value?.source === 'string') return value.source;
  const source = trialSource(value);
  if (source !== undefined) return source;
  throw new Error(msg('No script found. Load a .nte script or a JSON file containing source.'));
}

export async function importReportFile(
  file: Pick<File, 'size' | 'name' | 'text'> & Partial<Pick<File, 'arrayBuffer'>>,
  engine?: NtesimWasm,
  decode = (bytes: Uint8Array<ArrayBuffer>) => reportCodec('decode', bytes),
): Promise<ImportedReportBundle> {
  checkReportFileSize(file.size);
  let text: string;
  if (file.arrayBuffer) {
    let bytes = new Uint8Array(await file.arrayBuffer());
    checkReportFileSize(bytes.length);
    if (bytes.length !== file.size)
      throw new Error(msg('Damaged report: file length changed while reading.'));
    if (isPng(bytes)) bytes = await decode(extractPngReport(bytes).slice());
    else if (isReportContainer(bytes)) bytes = await decode(bytes);
    else if (!file.name.toLowerCase().endsWith('.json'))
      throw new Error(
        msg(
          'Unsupported report format. Choose JSON (.json), compressed report (.nter) or PNG (.png).',
        ),
      );
    checkReportJsonSize(bytes.length);
    try {
      text = new TextDecoder('utf-8', { fatal: true }).decode(bytes);
    } catch {
      throw new Error(msg('Damaged report: invalid UTF-8 JSON.'));
    }
  } else {
    if (!file.name.toLowerCase().endsWith('.json'))
      throw new Error(msg('Unsupported report format. Choose JSON format (.json), .nter or .png.'));
    text = await file.text();
    const size = new TextEncoder().encode(text).length;
    checkReportFileSize(size);
    checkReportJsonSize(size);
  }
  return importReportJson(text, engine);
}

async function importReportJson(text: string, engine?: NtesimWasm): Promise<ImportedReportBundle> {
  let raw: unknown;
  try {
    raw = parseLosslessJson(text);
  } catch {
    throw new Error(msg('Damaged report: invalid report JSON.'));
  }
  const value = documentObject(raw);
  if (typeof value?.source !== 'string') {
    if (trialSource(value) !== undefined)
      throw new Error(
        msg('This file contains a single trial. Use “Load script” to open its script.'),
      );
    throw new Error(msg('No simulation script found. Choose a file saved with “Save report”.'));
  }

  if (!value.aggregate || typeof value.aggregate !== 'object') {
    throw new Error(
      msg(
        "File does not contain simulation report data. Use 'Load script' to open just the script.",
      ),
    );
  }

  validateReportBundle(value);
  // A malformed location would otherwise crash the editor after replacing the draft.
  const issue = value.failed_trial?.execution.diagnostic;
  if (issue != null) {
    const loc = issue.loc;
    if (
      typeof issue.message !== 'string' ||
      typeof issue.code !== 'string' ||
      !loc ||
      !Number.isSafeInteger(loc.line) ||
      loc.line < 1 ||
      !Number.isSafeInteger(loc.column) ||
      loc.column < 1 ||
      !Number.isSafeInteger(loc.offset) ||
      loc.offset < 0 ||
      !Number.isSafeInteger(loc.length) ||
      loc.length < 0 ||
      loc.offset + loc.length > value.source.length
    )
      throw new Error(
        msg(
          'Invalid simulation report data. The failed trial has a damaged error record. Use “Load script” to recover the script.',
        ),
      );
  }
  const source = normalizeSource(value.source, engine ?? (await loadEngine()));
  const { samples, trials, aggregate, warnings, partial } = value;
  const result: TrialResult = {
    ...trialSetup(value),
    samples,
    trials,
    aggregate,
    warnings,
    partial,
  };

  return {
    source,
    result,
    failure: value.failure,
    failedTrial: value.failed_trial,
    cancelled: value.cancelled,
  };
}
export type ExportableSimulationState = Pick<
  ImportedReportBundle,
  'source' | 'failure' | 'failedTrial'
> & {
  result: TrialResult | null;
  status: string;
};

export type StoredReport = TrialResult &
  Pick<ImportedReportBundle, 'source' | 'cancelled' | 'failure'> & {
    schema_version: 1;
    quality?: TrialResult['aggregate']['quality'];
    game_dps_computed?: boolean;
    failed_trial: ImportedReportBundle['failedTrial'];
  };

export function serializeReportBundle(state: ExportableSimulationState, compact = false) {
  if (!state.result) throw new Error(msg('No delivered simulation results are available.'));
  const text = stringifyLosslessJson(
    {
      schema_version: 1,
      quality: state.result.aggregate.quality,
      game_dps_computed: state.result.aggregate.game_dps_computed,
      source: state.source,
      ...state.result,
      cancelled: state.status === 'stopped',
      failure: state.failure,
      failed_trial: state.failedTrial,
    } satisfies StoredReport,
    compact ? undefined : 2,
  );
  const size = new TextEncoder().encode(text).length;
  checkReportJsonSize(size);
  if (!compact) checkReportFileSize(size);
  return text;
}

export function generateTimestamp(date = new Date()): string {
  const pad = (n: number) => String(n).padStart(2, '0');
  const y = date.getFullYear();
  const m = pad(date.getMonth() + 1);
  const d = pad(date.getDate());
  const h = pad(date.getHours());
  const min = pad(date.getMinutes());
  const s = pad(date.getSeconds());
  return `${y}-${m}-${d}_${h}-${min}-${s}`;
}

export function generateConfigFilename(characters: string[] = []): string {
  const ts = generateTimestamp();
  const chars = characters
    .map((c) =>
      english
        .character(c)
        .toLowerCase()
        .replace(/[^a-z0-9_-]+/g, '-')
        .replace(/^-+|-+$/g, ''),
    )
    .filter(Boolean);
  const charPart = chars.length ? `-${chars.join('-')}` : '';
  return `${ts}${charPart}.nte`;
}

export function generateReportFilename(format: 'json' | 'nter' | 'png' = 'json'): string {
  const ts = generateTimestamp();
  return `${ts}-report.${format}`;
}

export function downloadFile(name: string, content: BlobPart, type = 'application/json') {
  const url = URL.createObjectURL(new Blob([content], { type })),
    a = document.createElement('a');
  a.href = url;
  a.download = name;
  document.body.append(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}
