import { validSummary, type Snapshot, type Summary } from '../../domain/reports/comparison';
import { decodeComparisonRecord } from './comparison-record';
import { reportCodec } from './report-codec';

export type Entry = Summary & { id: number; bytes: number };
export type HistoryIndex = {
  rows: Entry[];
  next: number;
  baseline: number | null;
  manual: number | null;
};
export type Change =
  | { type: 'add'; summary: Summary; body: Uint8Array }
  | { type: 'choose'; baseline: number | null; manual: number | null }
  | { type: 'clear' };
export const emptyIndex = (): HistoryIndex => ({ rows: [], next: 1, baseline: null, manual: null });
const MAX_ROWS = 1000,
  MAX_BYTES = 32 * 1024 * 1024;
class HistoryLimitError extends Error {}

function checked(value: unknown) {
  if (value === undefined) return emptyIndex();
  const data = value as HistoryIndex;
  if (
    !data ||
    !Array.isArray(data.rows) ||
    data.rows.length > MAX_ROWS ||
    !Number.isSafeInteger(data.next) ||
    data.next < 1 ||
    !data.rows.every(
      (row, i) =>
        validSummary(row) &&
        Number.isSafeInteger(row.id) &&
        row.id > 0 &&
        row.id < (data.rows[i - 1]?.id ?? data.next) &&
        Number.isSafeInteger(row.bytes) &&
        row.bytes > 0 &&
        row.bytes <= MAX_BYTES,
    ) ||
    ![data.baseline, data.manual].every(
      (id) => id === null || data.rows.some((row) => row.id === id),
    )
  )
    throw new Error('Invalid comparison history.');
  return data;
}

export function updateIndex(prev: HistoryIndex, change: Change): HistoryIndex {
  if (change.type === 'clear') return { ...emptyIndex(), next: prev.next };
  if (change.type === 'choose') {
    const exists = (id: number | null) => id !== null && prev.rows.some((row) => row.id === id);
    return {
      ...prev,
      baseline: exists(change.baseline) ? change.baseline : prev.baseline,
      manual: exists(change.manual) ? change.manual : null,
    };
  }
  const entry = { ...change.summary, id: prev.next, bytes: change.body.byteLength };
  const baseline = prev.baseline ?? entry.id;
  const rows = [entry, ...prev.rows];
  let size = rows.reduce((n, r) => n + r.bytes, 0);
  for (let i = rows.length - 1; i > 0 && (rows.length > MAX_ROWS || size > MAX_BYTES); i--) {
    if (rows[i].id === baseline || rows[i].id === prev.manual) continue;
    size -= rows[i].bytes;
    rows.splice(i, 1);
  }
  if (size > MAX_BYTES)
    throw new HistoryLimitError('Run exceeds available comparison history space.');
  return { ...prev, rows, baseline, next: prev.next + 1 };
}

function openDatabase() {
  return new Promise<IDBDatabase>((resolve, reject) => {
    const req = indexedDB.open('ntesim-compare', 1);
    req.onupgradeneeded = () => {
      req.result.createObjectStore('history');
    };
    req.onsuccess = () => {
      req.result.onversionchange = () => req.result.close();
      resolve(req.result);
    };
    req.onerror = () => reject(req.error);
    req.onblocked = () => reject(new Error('Comparison database blocked.'));
  });
}

// Read, select, prune and write in the same transaction across Studio tabs.
// The index never contains scripts, sample arrays or compressed payloads.
function transaction(db: IDBDatabase, change?: Change) {
  return new Promise<HistoryIndex>((resolve, reject) => {
    const tx = db.transaction('history', change ? 'readwrite' : 'readonly');
    const store = tx.objectStore('history');
    const req = store.get('index');
    let next: HistoryIndex;
    tx.onabort = () => reject(tx.error);
    tx.oncomplete = () => resolve(next);
    req.onsuccess = () => {
      try {
        if (change?.type === 'clear') {
          // A damaged index must not prevent removing stored scripts.
          const sequence = req.result?.next;
          next = emptyIndex();
          if (Number.isSafeInteger(sequence) && sequence > 0) next.next = sequence;
          store.clear();
          store.put(next, 'index');
          return;
        }
        const prev = checked(req.result);
        next = change ? updateIndex(prev, change) : prev;
        if (!change) return;
        if (change.type === 'add') {
          const keep = new Set(next.rows.map((x) => x.key));
          for (const row of prev.rows) if (!keep.has(row.key)) store.delete(row.key);
          store.put(change.body, change.summary.key);
        }
        store.put(next, 'index');
      } catch (error) {
        tx.abort();
        reject(error);
      }
    };
  });
}

export class ComparisonHistory {
  private db?: IDBDatabase;
  private session = new Map<string, Uint8Array>();
  private index = emptyIndex();
  temporary = false;
  get canClear() {
    return this.index.rows.length > 0 || (this.temporary && !!this.db);
  }
  async update(change?: Change) {
    if (!this.temporary || (this.db && change?.type === 'clear')) {
      try {
        this.db ??= await openDatabase();
        this.index = await transaction(this.db, change);
        if (change?.type === 'clear') {
          this.session.clear();
          this.temporary = false;
        }
        return this.index;
      } catch (error) {
        if (error instanceof HistoryLimitError) throw error;
        if (this.db && change?.type === 'clear')
          throw new Error('Could not clear stored comparisons. Please retry.');
        this.temporary = true;
      }
    }
    if (change) {
      this.index = updateIndex(this.index, change);
      if (change.type === 'add') this.session.set(change.summary.key, change.body);
      const keep = new Set(this.index.rows.map((row) => row.key));
      for (const key of this.session.keys()) if (!keep.has(key)) this.session.delete(key);
    }
    return this.index;
  }
  async read(row: Entry): Promise<Snapshot> {
    const { id, bytes, ...expected } = row;
    const buffer =
      this.session.get(row.key) ??
      (await new Promise<unknown>((resolve, reject) => {
        if (!this.db) return reject(new Error('Run unavailable.'));
        const req = this.db.transaction('history').objectStore('history').get(row.key);
        req.onsuccess = () => resolve(req.result);
        req.onerror = () => reject(req.error);
      }));
    if (!(buffer instanceof Uint8Array) || buffer.byteLength !== bytes)
      throw new Error('Missing comparison run #' + id + '.');
    const data = await reportCodec('decode', buffer.slice());
    return decodeComparisonRecord(data, expected);
  }
}
