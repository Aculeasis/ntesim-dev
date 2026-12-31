import assert from "node:assert/strict";
import test from "node:test";
import { execFileSync } from "node:child_process";
import {
  availableCpus,
  parseCpuList,
  validateAllocation,
} from "./affinity.mjs";

test("Linux CPU lists support disjoint ranges and normalize duplicates", () => {
  assert.deepEqual(parseCpuList("0-3,8,10-11,2\n"), [0, 1, 2, 3, 8, 10, 11]);
  assert.deepEqual(parseCpuList("7"), [7]);
  for (const value of ["", "3-1", "-1", "a", "1,", "0-1000001"])
    assert.throws(() => parseCpuList(value), /Invalid CPU/);
});

test("compute and dedicated controller placement stay in the original allocation", () => {
  validateAllocation([1, 2, 3], 0, [0, 1, 2, 3]);
  validateAllocation([4, 6], null, [4, 6]);
  assert.throws(
    () => validateAllocation([4, 6], 4, [4, 6]),
    /separate inherited/,
  );
  assert.throws(
    () => validateAllocation([1, 2], 0, [1, 2]),
    /separate inherited/,
  );
  assert.throws(
    () => validateAllocation([0, 1], null, [1, 2]),
    /outside inherited/,
  );
});

test("dedicated affinity leaves compute threads pinned and moves helpers", (t) => {
  if (availableCpus().length < 3)
    return t.skip("Requires three inherited CPUs");
  const module = new URL("./affinity.mjs", import.meta.url).href;
  const worker = `
    import { parentPort, workerData } from "node:worker_threads";
    import { currentTid, pinThread } from ${JSON.stringify(module)};
    pinThread(workerData);
    parentPort.postMessage(currentTid());
    parentPort.on("message", () => {});
  `;
  const script = `
    import assert from "node:assert/strict";
    import { Worker } from "node:worker_threads";
    import { once } from "node:events";
    import { availableCpus, pinController, threadLayout } from ${JSON.stringify(module)};
    const allowed = availableCpus();
    const threads = allowed.slice(1, 3).map((cpu) => new Worker(
      new URL("data:text/javascript," + encodeURIComponent(${JSON.stringify(worker)})),
      { workerData: cpu },
    ));
    try {
      const tids = new Set(await Promise.all(threads.map(async (w) => (await once(w, "message"))[0])));
      pinController(allowed[0], tids, allowed);
      const layout = threadLayout(tids);
      assert.deepEqual(
        layout.filter((x) => x.compute).flatMap((x) => x.cpus).sort((a,b) => a-b),
        allowed.slice(1, 3),
      );
      assert.ok(layout.filter((x) => !x.compute).every((x) =>
        x.cpus.length === 1 && x.cpus[0] === allowed[0]));
    } finally {
      await Promise.all(threads.map((w) => w.terminate()));
    }
  `;
  execFileSync(process.execPath, ["--input-type=module", "-e", script], {
    timeout: 30_000,
    stdio: "pipe",
  });
});
