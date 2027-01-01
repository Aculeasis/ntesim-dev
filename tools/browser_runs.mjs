import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { resumeInBrowser } from "./browser_resume.mjs";
import {
  importReport,
  portableReportAcceptance,
} from "./browser_report_exports.mjs";
import { teamListBusyAcceptance } from "./browser_team_list.mjs";
import {
  assertSelectSize,
  completed,
  source,
  exported,
  openReportMenu,
  nativeExperiment,
  heapUsage,
  workerHeap,
} from "./browser_support.mjs";

export async function editorDiagnosticsAcceptance(page) {
  const editor = page.locator("#script-input");
  const errors = page.locator("#diagnostics button");
  const card = page.locator("#trial-diagnostic");
  const marks = page.locator("#code-highlight .source-error");
  const selection = () =>
    editor.evaluate((e) => e.value.slice(e.selectionStart, e.selectionEnd));
  await editor.fill("# 😀\nfoo attack;\nbar skill;");
  await errors.filter({ hasText: "foo" }).click();
  await card.filter({ hasText: "foo" }).waitFor();
  await errors.filter({ hasText: "bar" }).click();
  await card.filter({ hasText: "bar" }).waitFor();
  await page.evaluate(
    () =>
      new Promise((resolve) =>
        requestAnimationFrame(() => requestAnimationFrame(resolve)),
      ),
  );
  assert.equal(await card.isVisible(), true);
  assert.equal(await marks.textContent(), "bar");
  await card.getByText("Edit line").click();
  await card.waitFor({ state: "hidden" });
  assert.equal(await selection(), "bar");
  assert.equal(await marks.textContent(), "bar");
  assert.equal(await errors.count(), 2);

  const strict = fs
    .readFileSync(
      new URL("../presets/studio/akane-stain.nte", import.meta.url),
      "utf8",
    )
    .replace(
      /^options .*;$/m,
      "options iteration=1000 duration=120 seed=42 swap_delay=200ms puka=20 strict=true;",
    )
    .replace("cr%=0.3 ", "cr%=0.8 ");
  await editor.fill(strict);
  await errors.filter({ hasText: "akane" }).waitFor();
  assert.equal(await marks.textContent(), "0.8");
  for (const [actor, total, value] of [
    ["akane", "101.5%", "0.8"],
    ["elyms", "100.5%", "0.69"],
  ]) {
    const issue = errors.filter({ hasText: actor });
    assert.ok((await issue.innerText()).includes(total));
    await issue.click();
    await card.filter({ hasText: actor }).waitFor();
    assert.equal(await marks.textContent(), value);
    await card.getByText("Edit line").click();
    assert.equal(await selection(), value);
  }
  await editor.fill(strict.replace("cr%=0.8 ", "cr%=0.785 "));
  assert.equal(await errors.count(), 1);
  assert.equal(await marks.textContent(), "0.69");

  const multiline = '"unterminated\nsecond line';
  await editor.fill(multiline);
  await errors.click();
  await card.waitFor();
  assert.equal((await marks.allTextContents()).join(""), multiline);
  assert.equal(await selection(), multiline);
  await card.getByText("Edit line").click();

  for (const draft of ["wait(1", "wait(1\n", "wait(1)\nfoo attack;"]) {
    await editor.fill(draft);
    await errors.click();
    await card.waitFor();
    assert.equal(await marks.textContent(), "");
    const marker = await marks.evaluate((e) => {
      const style = getComputedStyle(e, "::after");
      return [parseFloat(style.height), parseFloat(style.borderLeftWidth)];
    });
    assert.ok(marker.every((size) => size > 0));
    assert.deepEqual(
      await editor.evaluate((e) => [e.selectionStart, e.selectionEnd]),
      Array(2).fill(
        draft.includes("foo") ? draft.indexOf(")") + 1 : draft.length,
      ),
    );
    await card.getByText("Edit line").click();
  }
}

export async function inlineRecoveryAcceptance(page, root) {
  const viewport = page.viewportSize();
  await page.setViewportSize({ width: 1440, height: 940 });
  await editorDiagnosticsAcceptance(page);
  // The gallery rotation uses relaxed admission, which waits out cooldowns
  // and skips duplicate switches. Exercise the failure UI in strict mode.
  const valid = fs
    .readFileSync(path.join(root, "presets/studio/shinku-elyms.nte"), "utf8")
    .replace(/\r\n/g, "\n")
    .replace(
      /^options .*;$/m,
      "options strict=true stop=victory iteration=1 seed=42;",
    )
    .replace(
      /active shinku;[\s\S]*/,
      "active akane;\nakane skill;\nelyms swap;\nwait(1);\n",
    );
  const repeatedSwap = "elyms swap;\nelyms swap;";
  const broken = valid.replace("elyms swap;", repeatedSwap);
  const editor = page.locator("#script-input");
  const diagnostic = page.locator("#trial-diagnostic");
  const issue = page.locator(".run-issue");
  const status = page.locator(".trial-status");
  const repeatedSkill = valid.replace(
    "akane skill;",
    "akane skill;\nakane skill;",
  );
  await source(page, repeatedSkill);
  await page.locator("#run-btn").click();
  await diagnostic.waitFor();
  const cooldown = await diagnostic.getByRole("alert").innerText();
  assert.match(
    cooldown,
    /akane skill failed at .*s\. On cooldown for another [\d.]+s\./,
  );
  assert.equal(await status.locator(".trial-message").innerText(), cooldown);
  assert.match(await diagnostic.innerText(), /Action rejected/);
  assert.doesNotMatch(await diagnostic.innerText(), /admission/);
  assert.doesNotMatch(await diagnostic.innerText(), /cooldown until|Details/i);
  await source(page, broken);
  await page.locator("#run-btn").click();
  await diagnostic.waitFor();
  assert.match(
    await diagnostic.innerText(),
    /elyms swap failed .*already active/,
  );
  assert.equal(await page.locator(".executed-source,#run-progress").count(), 0);
  assert.equal(await editor.inputValue(), broken);
  const marker = page.locator(".trial-anchor");
  const box = await marker.boundingBox();
  assert.ok(box.y > 0 && box.y + box.height < page.viewportSize().height);
  await page.mouse.click(box.x + 50, box.y + box.height + 10);
  await marker.waitFor({ state: "hidden" });
  const cursor = await editor.evaluate((area) => area.selectionStart);
  // The click below the diagnostic should land on the next source line.
  const endOfSwap = broken.indexOf(repeatedSwap) + repeatedSwap.length;
  const following = broken.indexOf("\n", endOfSwap) + 1;
  assert.ok(following > 0);
  assert.ok(cursor >= following && cursor <= broken.indexOf("\n", following));
  await editor.fill(broken + "\n# new draft");
  assert.equal(await issue.count(), 0);
  await status.getByRole("button", { name: "Executed source" }).click();
  assert.equal(await status.locator(".executed-source").inputValue(), broken);
  await status.getByRole("button", { name: "Executed source" }).click();
  await page.setViewportSize({ width: 390, height: 844 });
  await editor.fill(broken);
  await issue.click();
  await diagnostic.waitFor();
  const token = await page
    .locator("#code-highlight .source-error")
    .boundingBox();
  const card = await diagnostic.boundingBox();
  assert.ok(
    card.y > token.y && card.y - token.y < 60 && card.x + card.width <= 390,
  );
  await diagnostic.getByText("Edit line").click();
  assert.equal(
    await editor.evaluate((area) =>
      area.value.slice(area.selectionStart, area.selectionEnd),
    ),
    "swap",
  );
  await issue.click();
  await diagnostic.getByText("Remove duplicate & retry").click();
  await page.locator('.trial-status[data-passed="true"]').waitFor();
  assert.equal(await editor.inputValue(), valid);
  assert.equal(await page.locator("#tab-results").isDisabled(), true);
  const saved = page.waitForEvent("download");
  await status.getByText("Download failure report").click();
  const report = JSON.parse(
    fs.readFileSync(await (await saved).path(), "utf8"),
  );
  assert.equal(report.execution.source, broken);
  await page.locator("#settings-btn").click();
  const apply = page.locator("#apply-settings");
  const footer = await apply.boundingBox();
  assert.ok(footer.y + footer.height <= page.viewportSize().height);
  await page.locator("#setting-puka").focus();
  await page.waitForFunction(
    () =>
      document.querySelector("#setting-puka").getBoundingClientRect().bottom <=
      document.querySelector(".settings-actions").getBoundingClientRect().top,
  );
  const delay = page.locator("#setting-input_delay");
  await assertSelectSize(page.locator("#setting-strict"), delay);
  await assertSelectSize(page.locator("#setting-stop"), delay);
  await delay.fill("0.0001");
  await apply.click();
  await page
    .locator("#setting-input_delay-error")
    .filter({ hasText: /3 decimal places/ })
    .waitFor();
  assert.ok(await delay.evaluate((field) => field === document.activeElement));
  await delay.fill("0.001");
  assert.equal(await delay.getAttribute("aria-invalid"), null);
  await page.keyboard.press("Escape");
  await editor.fill(valid.replace("elyms swap;", "elyms swpa;"));
  await issue.click();
  await diagnostic.getByText("Change to “swap”").click();
  assert.equal(await editor.inputValue(), valid);
  await page.setViewportSize(viewport);
}

export async function verifyTrialLifecycle({
  page,
  root,
  output,
  measure,
  receipt,
  server,
}) {
  const small =
    "options stop=victory iteration=1000 seed=42 crit=random;\nmint char lvl=80/80 awakening=0 talent=1 start_energy=0;\ntarget hp=100000000 def=0 resist%=0; active mint;\nwhile .time < 3 { mint attack; wait(1); }";
  await inlineRecoveryAcceptance(page, root);
  receipt.checks.push(
    "Inline diagnosis, stale draft protection and single-seed repair",
  );
  const full = await measure("1000 random source trials", small);
  assert.equal(full.samples[0].seed, 42);
  assert.equal(full.samples.at(-1).seed, 1041);
  const cardPositions = () =>
    page
      .locator(".character-card:visible")
      .first()
      .evaluate((card) =>
        [
          card,
          ...card.querySelectorAll(
            ".character-level, .element-item img, .set-item img, .set-item img + span",
          ),
        ].map((el) => {
          const { left, top } = el.getBoundingClientRect();
          return [left, top + scrollY];
        }),
      );
  for (const file of [
    "examples/mint-native-cycles.nte",
    "examples/baselines/daffodil.nte",
    "examples/incoming-shield-cycles.nte",
  ]) {
    let text = fs.readFileSync(path.join(root, file), "utf8");
    text = /iteration=\d+/.test(text)
      ? text.replace(/iteration=\d+/, "iteration=3")
      : text.replace("options ", "options iteration=3 ");
    await measure(file, text);
    const resultsPositions = await cardPositions();
    await page.locator("#tab-config").click();
    assert.deepEqual(await cardPositions(), resultsPositions, file);
  }
  // A stopped run stays bound to its executed source when the draft changes.
  receipt.portable_reports = await portableReportAcceptance(page, root, output);
  receipt.checks.push(receipt.portable_reports.checks);
  await source(page, small.replace("iteration=1000", "iteration=10000"));
  await page.locator("#run-btn").click();
  await page.locator("#stop-btn").waitFor();
  await page.locator("#result-meta").waitFor({ state: "visible" });
  await openReportMenu(page);
  assert.equal(await page.locator("#export-report-png").isDisabled(), true);
  assert.match(
    await page.locator("#report-png-reason").innerText(),
    /finish or stop/,
  );
  await page.keyboard.press("Escape");
  await page.keyboard.press("Escape");
  await teamListBusyAcceptance(page, exported);
  receipt.checks.push(
    "Team list busy protection and prior executed result identity",
  );
  const singleWorker = small.replace("options ", "options workers=1 ");
  const stopAtDelivery = async (delivery) => {
    await source(page, singleWorker);
    await page.evaluate((at) => {
      window.__browserAudit.stopAtDelivery = at;
    }, delivery);
    await page.locator("#run-btn").click();
    await page.waitForFunction(
      () =>
        !window.__browserAudit.stopAtDelivery &&
        !document.querySelector("#stop-btn"),
    );
  };
  await stopAtDelivery("first");
  await page.waitForFunction(() =>
    document
      .querySelector("#run-status")
      ?.textContent.startsWith("Simulation stopped"),
  );
  receipt.stop_latency_ms = await page.evaluate(
    () => performance.now() - window.__browserAudit.stopClickedAt,
  );
  const prefix = await exported(page);
  assert.ok(prefix.samples.length > 0 && prefix.samples.length < 1000);
  const workers = await page.evaluate(() => window.__browserAudit.workers);
  const edited = small.replace("seed=42", "seed=84");
  await source(page, edited);
  const resumeStarted = performance.now();
  const resume = page.getByRole("button", { name: "Resume", exact: true });
  await resume.click();
  await completed(page);
  const resumed = await exported(page);
  assert.equal(await page.locator("#script-input").inputValue(), edited);
  assert.equal(await resume.count(), 0);
  assert.deepEqual(resumed.samples, full.samples);
  assert.deepEqual(resumed.aggregate.metrics, full.aggregate.metrics);
  assert.equal(resumed.source, singleWorker);
  assert.ok(
    (await page.evaluate(() => window.__browserAudit.workers)) > workers,
  );
  receipt.resume = {
    retained_trials: prefix.samples.length,
    wall_ms: performance.now() - resumeStarted,
    active_work_ms: resumed.aggregate.elapsed_ms - prefix.aggregate.elapsed_ms,
  };
  receipt.checks.push(
    "Stop retains a strict delivered prefix; fresh Worker resume matches uninterrupted seeds/statistics and ignores the edited draft",
  );
  await importReport(page, {
    name: "stopped.json",
    buffer: Buffer.from(JSON.stringify(prefix)),
  });
  const warm = await page.evaluate(() => window.__browserAudit.workers);
  await resume.click();
  await completed(page);
  assert.ok((await page.evaluate(() => window.__browserAudit.workers)) > warm);
  assert.deepEqual((await exported(page)).samples, full.samples);
  // Stop can arrive after all trials have been delivered but before SUCCESS.
  await stopAtDelivery("last");
  const last = await exported(page);
  assert.equal(last.cancelled, false);
  assert.deepEqual(last.samples, full.samples);
  await importReport(page, {
    name: "complete.json",
    buffer: Buffer.from(JSON.stringify(last)),
  });
  await completed(page);
  // Simulate a saved compiled artifact from stale assets without changing production code.
  // Reuse the verified incomplete prefix instead of racing another short run.
  const stalePrefix = structuredClone(prefix);
  await page.evaluate(() => {
    window.__browserAudit.corruptResume = true;
  });
  const rejectedResume = await resumeInBrowser(
    page,
    server.url,
    receipt.artifacts,
    stalePrefix,
  );
  assert.equal(rejectedResume.type, "ERROR");
  assert.match(rejectedResume.error, /identity|mismatch|differ|fingerprint/);
  await page.evaluate(() => {
    window.__browserAudit.corruptResume = false;
  });
  await source(page, small.replace("iteration=1000", "iteration=2"));
  await page.locator("#run-btn").click();
  await completed(page);
  receipt.checks.push(
    "Incompatible compiled identity remains a visible failure; next run recovers in a fresh Worker",
  );
  await page.evaluate(() => {
    window.__browserAudit.failWithCancellationWord = true;
  });
  await source(page, small.replace("iteration=1000", "iteration=2"));
  await page.locator("#run-btn").click();
  await page.waitForFunction(() =>
    document
      .querySelector("#run-status")
      ?.textContent.includes("Execution failed: upstream cancelled"),
  );
  await page.evaluate(() => {
    window.__browserAudit.failWithCancellationWord = false;
  });
  assert.equal(
    await page.locator("#trial-diagnostic, #run-progress").count(),
    0,
  );
  await page.getByText("Retry run", { exact: true }).click();
  await completed(page);
  receipt.checks.push(
    "Error prose containing cancelled remains Failed, never Stopped",
  );
  return small;
}

export async function verifyComparison({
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
}) {
  // Native paired comparison is the browser bounded candidate-selection workload.
  const candidate = fs.readFileSync(
    path.join(root, "examples/mint-native-cycles.nte"),
    "utf8",
  );
  const baseline = candidate.replace(/iteration=\d+/, "iteration=2");
  const alternate = fs.readFileSync(
    path.join(root, "examples/mint-native-cycles-r1.nte"),
    "utf8",
  );
  await measure("Mint comparison baseline", baseline);
  assert.equal(await page.locator("#pin-baseline").count(), 0);
  await page.locator("#tab-compare").click();
  await page.getByText("Saving run…").waitFor({ state: "hidden" });
  const first = await page.locator("#choose-B em").textContent();
  await page.getByRole("button", { name: "Set B as baseline" }).click();
  await page.waitForFunction(
    (id) => document.querySelector("#choose-A em")?.textContent === id,
    first,
  );
  await measure(
    "Mint comparison candidate",
    alternate.replace(/iteration=\d+/, "iteration=2"),
  );
  await page.locator("#tab-compare").click();
  await page.locator(".overview-stats").waitFor();
  assert.match(await page.locator("#compare .context").innerText(), /2 pairs/);
  assert.equal(await page.locator("#choose-A em").textContent(), first);
  await page.locator("#compare-changes").click();
  assert.match(
    await page.locator("#script-changes pre").innerText(),
    /refine=1/,
  );
  await page.keyboard.press("Escape");
  await page.locator("#compare .swap").click();
  await page.waitForFunction(
    (id) => document.querySelector("#choose-B em")?.textContent === id,
    first,
  );
  await page.locator("#choose-B").click();
  await page.getByLabel("Find a run").fill(first);
  await page.locator(".rec-row.selected").waitFor();
  await page.keyboard.press("Escape");
  await page.locator("#tab-results").click();
  receipt.checks.push(
    "Stored comparison, executed changes, swap and history search",
  );
  const start = performance.now(),
    baselineCPU = await cpu();
  const comparisonText = await nativeExperiment(
    page,
    new URL("?comparison-audit", workerURL).href,
    wasmURL.href,
    {
      baseline,
      candidate: alternate,
      request: {
        schema_version: 1,
        seeds: [42, 43],
        max_events_per_run: 10000,
        max_total_events: 100000,
        max_receipt_bytes: 16777216,
      },
    },
    "compare_source_reports",
  );
  const search = JSON.parse(comparisonText);
  assert.equal(search.complete, true);
  assert.equal(search.pairs.length, 2);
  receipt.comparison = {
    wall_ms: performance.now() - start,
    cpu_seconds: (await cpu()) - baselineCPU,
    bytes: Buffer.byteLength(comparisonText),
    engine_source_sha256: search.baseline.engine_source_sha256,
    pairs: search.pairs.length,
    events: [...search.baseline.runs, ...search.candidate.runs].reduce(
      (n, run) => n + run.execution.report.total_events_processed,
      0,
    ),
    complete: search.complete,
    main_heap: await heapUsage(pageCDP.send.bind(pageCDP)),
    worker_heap: await workerHeap(browserCDP),
  };
  receipt.comparison.retained_memory_bytes = retainedMemory(
    receipt.comparison.main_heap,
    receipt.comparison.worker_heap,
  );
  assert.ok(
    receipt.comparison.retained_memory_bytes <= 512 * 1024 * 1024 &&
      receipt.comparison.wall_ms <= 30000 &&
      receipt.comparison.cpu_seconds <= 30 &&
      receipt.comparison.bytes <= 64 * 1024 * 1024,
  );
  const searchRequest = {
    schema_version: 1,
    experiment: {
      schema_version: 1,
      seeds: [42, 43],
      max_events_per_run: 10000,
      max_total_events: 100000,
      max_receipt_bytes: 33554432,
    },
    objective: { metric: "mean_dps", direction: "maximize" },
    candidates: [
      {
        id: "mind-royale-r1",
        source: alternate,
      },
      { id: "mind-royale-r5", source: candidate },
    ],
  };
  const searchCPU = await cpu(),
    searchStarted = performance.now();
  receipt.search = await nativeExperiment(
    page,
    new URL("?source-search-audit", workerURL).href,
    wasmURL.href,
    searchRequest,
    "search_source_reports",
  );
  receipt.search.wall_ms = performance.now() - searchStarted;
  receipt.search.cpu_seconds = (await cpu()) - searchCPU;
  receipt.search.main_heap = await heapUsage(pageCDP.send.bind(pageCDP));
  receipt.search.worker_heap = await workerHeap(
    browserCDP,
    "source-search-audit",
  );
  receipt.search.retained_memory_bytes = retainedMemory(
    receipt.search.main_heap,
    receipt.search.worker_heap,
  );
  await page.evaluate(() => {
    window.__searchWorker.terminate();
    delete window.__searchWorker;
    delete window.__searchResult;
  });
  assert.equal(receipt.search.complete, true);
  assert.equal(receipt.search.success, true);
  assert.equal(receipt.search.completed, 4);
  assert.equal(receipt.search.ranking.length, 2);
  assert.equal(
    receipt.search.engine_source_sha256,
    receipt.engine_source_sha256,
  );
  assert.ok(
    receipt.search.wall_ms <= 30000 &&
      receipt.search.cpu_seconds <= 30 &&
      receipt.search.report_bytes <= 64 * 1024 * 1024 &&
      receipt.search.retained_memory_bytes <= 512 * 1024 * 1024,
  );
  receipt.checks.push(
    "Actual Rust candidate search over two refinements/two seeds, exact checkpoint text and fresh Worker continuation",
  );
}
