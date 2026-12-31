// Run from the repository root with Node's native navigator and Studio's Worker policy.
import { readFileSync, appendFileSync, writeFileSync } from "node:fs";
import { registerHooks } from "node:module";
import path from "node:path";
import { pathToFileURL } from "node:url";
import {
  Worker,
  isMainThread,
  workerData,
  parentPort,
} from "node:worker_threads";

import { compareTeam, comparisonProtocol, summarize } from "./comparison.mjs";
import { measurementProfile } from "./profile.mjs";
import {
  availableCpus,
  currentTid,
  pinController,
  pinThread,
  threadLayout,
  validateAllocation,
} from "./affinity.mjs";

const url = (file) => pathToFileURL(path.resolve(file)).href;
const workerRoot = "web/src/infrastructure/worker/";
const computeTids = new Set();
const workerReadiness = [];

if (!isMainThread) {
  // Pin just this thread. Never widen the inherited set of available CPUs.
  pinThread(workerData.cpu);
  registerHooks({
    resolve(specifier, context, next) {
      return next(
        specifier.endsWith("/target/wasm-bindgen/bindings.js")
          ? url(workerData.bindings)
          : specifier,
        context,
      );
    },
  });
  await import(url("web/tests/node_worker_bridge.mjs"));
  parentPort.postMessage({ benchmarkReady: currentTid() });
} else {
  await run();
}

function createWorker(bindings, cpu) {
  const worker = new Worker(new URL(import.meta.url), {
    workerData: { bindings, cpu, script: url(workerRoot + "worker.ts") },
  });
  const adapter = {
    terminate: () => worker.terminate(),
    postMessage: (message, transfer) => worker.postMessage(message, transfer),
  };
  let ready;
  const startup = new Promise((resolve, reject) => {
    ready = resolve;
    worker.once("error", reject);
  });
  // Legacy placement starts Workers lazily and need not await the handshake.
  void startup.catch(() => {});
  workerReadiness.push(startup);
  worker.on("message", (data) => {
    if (data.benchmarkReady) {
      computeTids.add(data.benchmarkReady);
      ready();
    } else adapter.onmessage({ data });
  });
  worker.on("error", (error) => adapter.onerror?.(error));
  return adapter;
}

async function run() {
  const { readStudioPresets, sha256 } = await import(
    url("tools/studio_presets.mjs")
  );
  const { scripts } = readStudioPresets();
  const teams = scripts.filter((s) => s.selectable);
  if (!teams.length) throw new Error("Empty Team list");
  const { register } = await import(
    url("cache/web/node_modules/tsx/dist/esm/api/index.mjs")
  );
  register({ tsconfig: path.resolve("web/tsconfig.runtime.json") });
  const { SimulationController } = await import(
    url(workerRoot + "controller.ts")
  );
  // Studio guards navigator with a browser check. Keep Node's real hardwareConcurrency.
  globalThis.window = globalThis;
  const { defaultWorkerCount } = await import(url(workerRoot + "pool.ts"));
  const {
    output,
    workers,
    noisePercent,
    placement,
    controllerCpu,
    warmupPairs,
    balancedPairs,
  } = measurementProfile(process.argv.slice(2), defaultWorkerCount());
  const allowed = availableCpus();
  validateAllocation(placement, controllerCpu, allowed);
  const engines = {};
  const hashes = {};
  for (const side of "AB") {
    const dir = path.join(output, side);
    const wasmSource = readFileSync(path.join(dir, "ntesim_wasm_bg.wasm"));
    hashes[side] = sha256(wasmSource);
    let next = 0;
    engines[side] = new SimulationController({
      wasmSource,
      workerCount: workers,
      workerFactory: () =>
        createWorker(
          path.join(dir, "bindings.js"),
          placement[next++ % workers],
        ),
    });
  }
  const record = (row) => {
    appendFileSync(path.join(output, "runs.jsonl"), JSON.stringify(row) + "\n");
  };
  const host = {
    node: process.version,
    workers,
    placement,
    controllerCpu,
    allowed,
    hashes,
    teams: teams.length,
    protocol: comparisonProtocol(warmupPairs, balancedPairs),
    noisePercent,
  };
  console.log(host);
  record(host);
  async function measure(side, source) {
    // Do this outside the timing interval, including for lazily created helpers.
    if (controllerCpu !== null)
      pinController(controllerCpu, computeTids, allowed);
    const start = performance.now();
    const result = await engines[side].execute("SIMULATE_NTE", { source });
    const ms = performance.now() - start;
    const { aggregate, trials, samples, report } = result;
    if (
      result.partial ||
      !trials ||
      samples.length !== trials ||
      aggregate.completed !== trials ||
      !aggregate.game_dps_computed ||
      aggregate.quality === "incomplete"
    )
      throw new Error("Incomplete or unsupported trials");
    return {
      side,
      ms,
      trials,
      engine: report.engine_source_sha256,
      samples: sha256(JSON.stringify(samples)),
    };
  }
  const completed = [];
  try {
    if (controllerCpu !== null) {
      // All compute threads must inherit the original allocation before the
      // parent is pinned. Do not re-create pools from its narrowed affinity.
      for (const engine of Object.values(engines)) engine.pool.ensure(workers);
      await Promise.all(workerReadiness);
      pinController(controllerCpu, computeTids, allowed);
    }
    for (const { id, label, source } of teams) {
      const row = { id, label, source: sha256(source) };
      try {
        Object.assign(
          row,
          await compareTeam((side) => measure(side, source), noisePercent, {
            warmupPairs,
            balancedPairs,
          }),
        );
        completed.push(row);
      } catch (error) {
        row.error = error.message;
        console.error("Excluded", id, row.error);
        for (const engine of Object.values(engines)) engine.terminateWorker();
        if (controllerCpu !== null) throw error;
      }
      record(row);
    }
  } finally {
    host.affinity = threadLayout(computeTids);
    record({ phase: "affinity", threads: host.affinity });
    for (const engine of Object.values(engines)) engine.terminateWorker();
  }

  if (!completed.length) throw new Error("No complete comparisons");
  const summary = summarize(completed);
  writeFileSync(
    path.join(output, "summary.json"),
    JSON.stringify(
      { ...host, completed: completed.length, ...summary },
      null,
      2,
    ) + "\n",
  );
  const percent = (n) => (n > 0 ? "+" : "") + n.toFixed(2) + "%";
  console.log(
    `${completed.length}/${teams.length} compared, ${summary.rechecked} rechecked, ${summary.confirmed.length} confirmed`,
  );
  console.log("Median team change", percent(summary.median));
  console.log("Total simulation time change", percent(summary.total));
  for (const team of summary.confirmed) {
    console.log(
      team.id,
      percent(team.delta),
      "recheck",
      percent(team.repeat),
      team.changed ? "(simulation samples differ)" : "",
    );
  }
  if (completed.length !== teams.length) process.exitCode = 1;
}
