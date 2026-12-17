// Run from the repository root with Node's native navigator and Studio's Worker policy.
import { execFileSync } from "node:child_process";
import { readFileSync, readlinkSync, appendFileSync } from "node:fs";
import { registerHooks } from "node:module";
import path from "node:path";
import { pathToFileURL } from "node:url";
import { Worker, isMainThread, workerData } from "node:worker_threads";

import { compareTeam, summarize, NOISE_PERCENT } from "./comparison.mjs";

const url = (file) => pathToFileURL(path.resolve(file)).href;
const workerRoot = "web/src/infrastructure/worker/";

if (!isMainThread) {
  // Pin just this thread. Never widen the inherited set of available CPUs.
  const tid = path.basename(readlinkSync("/proc/thread-self"));
  execFileSync("taskset", ["-pc", String(workerData.cpu), tid]);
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
  worker.on("message", (data) => adapter.onmessage({ data }));
  worker.on("error", (error) => adapter.onerror(error));
  return adapter;
}

async function run() {
  const [output, ...cpus] = process.argv.slice(2);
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
  const workers = defaultWorkerCount();
  const placement = cpus.slice(0, workers);
  if (new Set(placement).size !== workers)
    throw new Error("Insufficient distinct CPUs");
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
    hashes,
    teams: teams.length,
    warmup: "AB",
    noisePercent: NOISE_PERCENT,
  };
  console.log(host);
  record(host);
  async function measure(side, source) {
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
    for (const { id, label, source } of teams) {
      const row = { id, label, source: sha256(source) };
      try {
        Object.assign(row, await compareTeam((side) => measure(side, source)));
        completed.push(row);
      } catch (error) {
        row.error = error.message;
        console.error("Excluded", id, row.error);
        for (const engine of Object.values(engines)) engine.terminateWorker();
      }
      record(row);
    }
  } finally {
    for (const engine of Object.values(engines)) engine.terminateWorker();
  }

  if (!completed.length) throw new Error("No complete comparisons");
  const summary = summarize(completed);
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
