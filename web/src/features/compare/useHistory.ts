import { useCallback, useEffect, useRef, useState } from 'react';
import { errorMessage } from '../../components/ui/format';
import { tr } from '../../domain/locale';
import { eligible, mismatch, snapshot, type Snapshot } from '../../domain/reports/comparison';
import {
  ComparisonHistory,
  emptyIndex,
  type Change,
} from '../../infrastructure/storage/comparison-history';
import { encodeComparisonRecord } from '../../infrastructure/storage/comparison-record';
import { reportCodec } from '../../infrastructure/storage/report-codec';
import { loadEngine } from '../../infrastructure/wasm/load';
import type { SimulationState } from '../simulation/useSimulation';

export function useHistory(run: SimulationState) {
  const [store] = useState(() => new ComparisonHistory());
  const [index, setIndex] = useState(emptyIndex);
  const [warning, warn] = useState('');
  const [saving, setSaving] = useState(false);
  const saved = useRef<{ run: number; key: string } | null>(null);
  const queue = useRef(Promise.resolve());
  const submit = useCallback(
    (make?: () => Change | Promise<Change>) => {
      const task = queue.current.then(async () => {
        const change = await make?.();
        const next = await store.update(change);
        setIndex((prev) =>
          !change &&
          prev.next === next.next &&
          prev.baseline === next.baseline &&
          prev.manual === next.manual &&
          prev.rows.length === next.rows.length &&
          !store.temporary
            ? prev
            : next,
        );
        if (change) warn('');
      });
      queue.current = task.catch((e) => warn(errorMessage(e)));
      return queue.current;
    },
    [store],
  );
  useEffect(() => {
    const refresh = () => void submit();
    refresh();
    window.addEventListener('focus', refresh);
    return () => window.removeEventListener('focus', refresh);
  }, [submit]);
  const { result, status, runId, runName } = run;
  useEffect(() => {
    if (
      !result ||
      status !== 'completed' ||
      !runName ||
      saved.current?.run === runId ||
      !eligible(result)
    )
      return;
    const key = crypto.getRandomValues(new Uint32Array(4)).join('-'),
      time = Date.now();
    saved.current = { run: runId, key };
    setSaving(true);
    void submit(async () => {
      const engine = await loadEngine();
      const context = engine.invoke<string>('studio_comparison_context', result.compiled).data;
      const data = snapshot(result, context, runName, key, time);
      const body = await reportCodec('encode', encodeComparisonRecord(data, result.samples));
      return { type: 'add', summary: data.summary, body };
    }).finally(() => {
      if (saved.current?.run === runId) setSaving(false);
    });
  }, [result, status, runId, runName, submit]);
  const { rows, baseline, manual } = index;
  const a = rows.find((x) => x.id === baseline);
  const b =
    manual === null
      ? rows[0]?.id === baseline
        ? undefined
        : rows[0]
      : rows.find((x) => x.id === manual);
  const current =
    saved.current?.run === runId ? rows.find((x) => x.key === saved.current?.key) : undefined;
  const choose = (base: number | null, other: number | null) =>
    submit(() => ({ type: 'choose', baseline: base, manual: other }));
  return {
    rows,
    a,
    b,
    current,
    recorded: saved.current?.run === runId,
    saving,
    warning: warning && tr('Comparison history: {0}', warning),
    temporary: store.temporary,
    following: manual === null,
    store,
    pin: (id: number) => choose(id, null),
    selectA: (id: number) => choose(id, manual),
    selectB: (id: number | null) => choose(baseline, id),
    swap: () => a && b && choose(b.id, a.id),
    clear: () => submit(() => ({ type: 'clear' })),
  };
}
export type HistoryState = ReturnType<typeof useHistory>;

export function usePair({ a, b, store }: HistoryState): { pair?: Snapshot[]; error?: string } {
  const [loaded, setLoaded] = useState<{ key: string; pair?: Snapshot[]; error?: string }>();
  const problem = a && b ? mismatch(a, b) : null;
  const key = a && b && !problem ? a.key + ':' + b.key : null;
  useEffect(() => {
    if (!a || !b || !key) return;
    let stale = false;
    Promise.all([store.read(a), store.read(b)])
      .then((pair) => {
        if (!stale) setLoaded({ key, pair });
      })
      .catch((e) => {
        if (!stale)
          setLoaded({
            key,
            error: tr('Could not compare runs #{0} and #{1}. {2}', a.id, b.id, errorMessage(e)),
          });
      });
    return () => {
      stale = true;
    };
  }, [a, b, key, store]);
  if (problem) return { error: tr('{0}. Choose matching runs to compare.', problem) };
  return loaded?.key === key ? loaded : {};
}
