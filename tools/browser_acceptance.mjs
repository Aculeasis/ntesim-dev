import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import os from "node:os";
import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import { fileURLToPath, pathToFileURL } from "node:url";
import { clockWorkloads, throughputWorkloads } from "./browser_workloads.mjs";
import {
  verifyStartup,
  verifyWorkspace,
  verifyNavigationAndImport,
} from "./browser_workspace.mjs";
import { verifyTrialLifecycle, verifyComparison } from "./browser_runs.mjs";
import {
  verifyOfflineUpgrade,
  verifyDegradedStartup,
} from "./browser_offline.mjs";
import {
  serve,
  instrument,
  exported,
  source,
  completed,
  heapUsage,
  workerHeap,
} from "./browser_support.mjs";

const root = fileURLToPath(new URL("../", import.meta.url));
const clockBaseline = process.argv.includes("--clock-baseline");
const throughputBaseline = process.argv.includes("--throughput-baseline");
const throughputOnly =
  throughputBaseline || process.argv.includes("--throughput");
const archivedBaseline = clockBaseline || throughputBaseline;
const clockOnly =
  clockBaseline ||
  throughputOnly ||
  process.argv.includes("--clock-performance");
const baselineRoot = path.resolve(
  root,
  throughputBaseline
    ? process.env.NTESIM_THROUGHPUT_REFERENCE ||
        "cache/exact-throughput/original"
    : "cache/relative-duration/baseline",
);
const baselineIdentity = archivedBaseline
  ? JSON.parse(
      fs.readFileSync(
        path.join(baselineRoot, "artifact-identity.json"),
        "utf8",
      ),
    )
  : null;
const site = path.resolve(
  process.env.NTESIM_BROWSER_SITE ||
    (archivedBaseline
      ? path.join(baselineRoot, "site")
      : path.join(root, "target/web")),
);
const modulePath = process.env.NTESIM_PLAYWRIGHT_MODULE;
const output = path.resolve(
  root,
  process.env.NTESIM_BROWSER_OUTPUT || "cache/browser-acceptance/current",
);
assert.ok(output.startsWith(path.resolve(root, "cache") + path.sep));
fs.mkdirSync(output, { recursive: true });
const receipt = {
  passed: false,
  status: "running",
  measured_utc: new Date().toISOString(),
  platform: os.platform(),
  release: os.release(),
  cpu: os.cpus()[0].model,
  cpu_limit: 4,
  node: process.version,
  runs: [],
  checks: [],
};
const save = () =>
  fs.writeFileSync(
    path.join(output, "measurement.json"),
    JSON.stringify(receipt, null, 2) + "\n",
  );
save();
let server, browser, context, page, browserCDP, pageCDP;
const errors = [];
const cpu = async () =>
  (await browserCDP.send("SystemInfo.getProcessInfo")).processInfo.reduce(
    (n, p) => n + p.cpuTime,
    0,
  );
const sha = (bytes) => createHash("sha256").update(bytes).digest("hex");
const buildFiles = (directory) =>
  fs
    .readdirSync(directory, { withFileTypes: true })
    .flatMap((entry) =>
      entry.isDirectory()
        ? buildFiles(path.join(directory, entry.name))
        : [path.join(directory, entry.name)],
    );
const artifactHashes = () =>
  Object.fromEntries(
    buildFiles(site)
      .sort()
      .map((file) => [
        "target/web/" + path.relative(site, file).replaceAll("\\", "/"),
        sha(fs.readFileSync(file)),
      ]),
  );
const audit = () =>
  page.evaluate(() => ({
    messages: window.__browserAudit.messages,
    bytes: window.__browserAudit.bytes,
    encode_ms: window.__browserAudit.encode_ms,
    post_ms: window.__browserAudit.post_ms,
    updates: window.__browserAudit.updates,
  }));
const retainedMemory = (...heaps) =>
  heaps.reduce(
    (sum, h) =>
      sum +
      h.usedSize +
      h.backingStorageSize +
      h.wasm_memory_bytes.reduce((n, bytes) => n + bytes, 0),
    0,
  );
async function measure(name, text) {
  await source(page, text);
  const before = await audit();
  const baseline = await cpu(),
    start = performance.now();
  await page.locator("#run-btn").click();
  await completed(page);
  const wall = performance.now() - start,
    cpuSeconds = (await cpu()) - baseline;
  const heap = await heapUsage(pageCDP.send.bind(pageCDP)),
    worker = await workerHeap(browserCDP);
  const result = await exported(page);
  const transport = await audit();
  for (const field of ["messages", "bytes", "encode_ms", "post_ms"])
    transport[field] -= before[field];
  let offset = 0;
  for (const update of transport.updates) {
    assert.equal(update.offset, offset);
    offset += update.count;
    assert.equal(update.completed, offset);
  }
  assert.equal(offset, result.trials);
  assert.equal(transport.updates[0].completed, 1);
  assert.equal(
    result.report.engine_source_sha256,
    receipt.engine_source_sha256,
    "Production engine must match current source",
  );
  const row = {
    name,
    source_sha256: sha(text),
    engine_source_sha256: result.report.engine_source_sha256,
    requested: result.trials,
    completed: result.samples.length,
    events: result.samples.reduce((n, s) => n + s.events, 0),
    wall_ms: wall,
    cpu_seconds: cpuSeconds,
    main_heap: heap,
    worker_heap: worker,
    serialized_retention_bytes: Buffer.byteLength(JSON.stringify(result)),
    transport,
  };
  assert.equal(result.samples.length, result.trials);
  assert.ok(wall <= 30000 && cpuSeconds <= 30, "Browser workload time budget");
  const memory = retainedMemory(heap, worker);
  row.retained_memory_bytes = memory;
  assert.ok(memory <= 512 * 1024 * 1024, "Retained JS/WASM memory budget");
  assert.ok(row.serialized_retention_bytes <= 64 * 1024 * 1024);
  assert.ok(row.events <= 100000);
  receipt.runs.push(row);
  save();
  return result;
}

try {
  if (!modulePath)
    throw Error(
      "Set NTESIM_PLAYWRIGHT_MODULE to the installed Playwright index.mjs.",
    );
  const { chromium } = await import(
    pathToFileURL(path.resolve(modulePath)).href
  );
  receipt.playwright = JSON.parse(
    fs.readFileSync(path.join(path.dirname(modulePath), "package.json")),
  ).version;
  const environment = JSON.parse(
    execFileSync(
      process.platform === "win32" ? "python" : "python3",
      [
        "-c",
        'import sys,json; sys.path.insert(0, sys.argv[1]); from cargo import engine_source_sha256; from cpu_limit import limit_cpus; print(json.dumps({"engine":engine_source_sha256(),"cpus":limit_cpus(4)}))',
        path.join(root, "tools"),
      ],
      { encoding: "utf8" },
    ),
  );
  receipt.engine_source_sha256 = archivedBaseline
    ? baselineIdentity.engine_source_sha256
    : environment.engine;
  receipt.clock_measurement = clockBaseline
    ? "archived-before"
    : "current-after";
  receipt.cpu_affinity = environment.cpus;
  receipt.artifacts = artifactHashes();
  if (throughputBaseline) {
    assert.deepEqual(
      receipt.artifacts,
      Object.fromEntries(
        Object.entries(baselineIdentity.assets).map(([name, digest]) => [
          "target/web/" + name,
          digest,
        ]),
      ),
      "Archived throughput site differs from its manifest",
    );
  }
  receipt.tools = Object.fromEntries(
    [
      "browser_acceptance.mjs",
      "browser_workloads.mjs",
      "browser_workspace.mjs",
      "browser_runs.mjs",
      "browser_offline.mjs",
      "browser_support.mjs",
      "browser_team_list.mjs",
      "browser_share_links.mjs",
      "browser_resume.mjs",
      "browser_report_exports.mjs",
      "verify_browser_trials.mjs",
    ].map((file) => [
      file,
      sha(fs.readFileSync(path.join(root, "tools", file))),
    ]),
  );
  const deployedWasm = buildFiles(site).filter((file) =>
    file.endsWith(".wasm"),
  );
  assert.equal(deployedWasm.length, 2);
  assert.equal(
    sha(
      fs.readFileSync(
        deployedWasm.find((file) => file.includes("ntesim_wasm_bg")),
      ),
    ),
    sha(
      fs.readFileSync(
        archivedBaseline
          ? path.join(baselineRoot, "wasm-bindgen/ntesim_wasm_bg.wasm")
          : path.join(root, "target/wasm-bindgen/ntesim_wasm_bg.wasm"),
      ),
    ),
    "Production WASM is stale",
  );
  server = await serve(site, "/ntesim-dev/");
  browser = await chromium.launch({
    channel: process.env.NTESIM_BROWSER_CHANNEL || "chrome",
    headless: true,
  });
  context = await browser.newContext({
    viewport: { width: 1440, height: 1000 },
    reducedMotion: "reduce",
    acceptDownloads: true,
  });
  await instrument(context);
  if (throughputOnly) {
    await context.addInitScript(() => {
      const audit = (window.__throughputAudit = {
        created: 0,
        run_at_ms: null,
        requests: [],
        responses: [],
        dom: [],
        first_render_ms: null,
      });
      const NativeWorker = window.Worker;
      window.Worker = class extends NativeWorker {
        constructor(...args) {
          super(...args);
          const worker = audit.created++;
          this.__measurementId = worker;
          this.addEventListener("message", ({ data }) => {
            if (audit.run_at_ms === null) return;
            const result = data.result?.data ?? data.result;
            audit.responses.push({
              worker,
              id: data.id,
              type: data.type,
              stage: data.stage,
              first_execution:
                result?.first_execution != null || data.type === "UPDATE",
              at_ms: performance.now() - audit.run_at_ms,
            });
          });
        }
        postMessage(message, ...args) {
          if (audit.run_at_ms !== null)
            audit.requests.push({
              worker: this.__measurementId,
              id: message.id,
              type: message.type,
              action: message.payload?.action,
              offset: message.payload?.start_offset,
              count: message.payload?.count,
              at_ms: performance.now() - audit.run_at_ms,
            });
          super.postMessage(message, ...args);
        }
      };
      document.addEventListener(
        "click",
        (event) => {
          if (event.target.closest?.("#run-btn"))
            Object.assign(audit, {
              run_at_ms: performance.now(),
              requests: [],
              responses: [],
              dom: [],
              first_render_ms: null,
            });
        },
        true,
      );
      document.addEventListener("DOMContentLoaded", () => {
        let previous;
        new MutationObserver(() => {
          if (audit.run_at_ms === null) return;
          const status = document.querySelector("#run-status")?.textContent;
          if (status !== previous) {
            audit.dom.push({
              status,
              at_ms: performance.now() - audit.run_at_ms,
            });
            previous = status;
          }
          if (
            audit.first_render_ms === null &&
            /iterations\s+1\s*\/\s*1000/.test(
              document.querySelector("#result-meta")?.textContent ?? "",
            )
          )
            audit.first_render_ms = performance.now() - audit.run_at_ms;
        }).observe(document.body, {
          childList: true,
          subtree: true,
          characterData: true,
        });
      });
    });
  }
  page = await context.newPage();
  page.setDefaultTimeout(30000);
  page.on("pageerror", (error) => errors.push(String(error)));
  browserCDP = await browser.newBrowserCDPSession();
  pageCDP = await context.newCDPSession(page);
  receipt.browser = browser.version();
  receipt.wasm_sha256 = sha(
    fs.readFileSync(
      archivedBaseline
        ? path.join(baselineRoot, "wasm-bindgen/ntesim_wasm_bg.wasm")
        : path.join(root, "target/wasm-bindgen/ntesim_wasm_bg.wasm"),
    ),
  );
  receipt.web_index_sha256 = sha(
    fs.readFileSync(path.join(site, "index.html")),
  );
  await page.goto(server.url);
  await page.waitForFunction(
    () => document.querySelector("#run-btn")?.disabled === false,
  );
  await page.waitForFunction(() => {
    const images = [...document.querySelectorAll(".character-card img")];
    return (
      images.length >= 4 &&
      images.every((image) => image.complete && image.naturalWidth > 0)
    );
  });
  if (throughputOnly)
    await throughputWorkloads({
      root,
      page,
      receipt,
      audit,
      cpu,
      browserCDP,
      pageCDP,
      output,
      sha,
      retainedMemory,
      save,
    });
  else await clockWorkloads({ page, clockBaseline, measure, receipt, save });
  if (!clockOnly) {
    receipt.startup = await verifyStartup(browser, server.url, output);
    receipt.checks.push(
      "HTML engine preload precedes application JS, reuses one request and preserves loading team/editor bounds at 1440/900/700/390px",
    );
    const { build, workerURL, wasmURL } = await verifyWorkspace({
      page,
      receipt,
      server,
      site,
      buildFiles,
      output,
      root,
      browser,
    });
    const small = await verifyTrialLifecycle({
      page,
      root,
      output,
      measure,
      receipt,
      server,
    });
    await verifyComparison({
      page,
      root,
      measure,
      receipt,
      cpu,
      pageCDP,
      browserCDP,
      retainedMemory,
      workerURL,
      wasmURL,
    });
    await verifyNavigationAndImport({ page, receipt, output, small });
    await verifyOfflineUpgrade({
      page,
      receipt,
      output,
      small,
      server,
      context,
    });
    await verifyDegradedStartup({
      browser,
      build,
      errors,
      receipt,
      server,
      small,
    });
  }
  assert.deepEqual(
    artifactHashes(),
    receipt.artifacts,
    "Build artifacts changed during acceptance",
  );
  assert.deepEqual(errors, []);
  receipt.errors = errors;
  receipt.passed = true;
  receipt.status = "complete";
  save();
  console.log(
    `${throughputOnly ? "Browser throughput measurement completed" : "Browser acceptance passed"}; ${receipt.runs.length} measured workloads; receipt ${path.join(output, "measurement.json")}`,
  );
} catch (error) {
  receipt.status = "failed";
  receipt.error = String(error);
  receipt.errors = errors;
  if (page && !page.isClosed()) {
    receipt.visible_status = await page.evaluate(() => ({
      run: document.querySelector("#run-status")?.textContent,
      results: document.querySelector("#run-status")?.textContent,
      diagnostics: document.querySelector("#diagnostics")?.textContent,
    }));
    await page.screenshot({
      path: path.join(output, "failure.png"),
      fullPage: true,
    });
  }
  save();
  throw error;
} finally {
  try {
    await context?.close();
    await browser?.close();
    await server?.close();
  } catch (error) {
    receipt.passed = false;
    receipt.status = "failed";
    receipt.error = `Cleanup failed: ${error}`;
    save();
    throw error;
  }
}
