import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { source, exported, heapUsage, workerHeap } from "./browser_support.mjs";

export async function clockWorkloads({
  page,
  clockBaseline,
  measure,
  receipt,
  save,
}) {
  const party = `mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
    zero char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
    sakiri char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
    edgar char lvl=80/80 awakening=0 talent=1,1,1 qte=1;`;
  const workloads = [
    [
      "Clock no-Ultimate control",
      `options duration=120 iteration=8 crit=fixed; ${party}
      target hp=1000000000 def=0 resist%=0; active mint;
      repeat 10 { mint attack; wait(1); }`,
    ],
    [
      "Clock ordinary multi-character Ultimates",
      `options duration=120 iteration=8 crit=fixed; ${party}
      target hp=1000000000 def=0 resist%=0; active mint;
      mint burst; zero burst; sakiri burst; edgar burst;`,
    ],
    [
      "Clock continuing Hotori",
      `options duration=120 iteration=8 crit=fixed;
      mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_cycle=100;
      hotori char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_cycle=100 start_energy=0;
      hathor char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_cycle=100;
      zero char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
      target hp=1000000000 def=0 resist%=0; active mint;
      wait(20); hotori swap; wait(1); hathor swap; wait(1); hotori burst;
      while .hotori.time_stop.active { hotori attack[window=attack]; }
      wait(20); hotori burst;
      while .hotori.time_stop.active { hotori attack[window=attack]; }`,
    ],
  ];
  for (const [name, text] of workloads) {
    const result = await measure(name, text);
    const row = receipt.runs.at(-1);
    // The archived pre-change engine retains its original report format only
    // inside this measurement boundary; Studio never accepts obsolete reports.
    row.clock_contract = clockBaseline
      ? "archived-single-combat-clock"
      : result.report.clock_contract;
    row.absolute_elapsed_us = clockBaseline
      ? result.report.elapsed_us
      : result.report.absolute_elapsed_us;
    row.relative_elapsed_us = clockBaseline
      ? null
      : result.report.relative_elapsed_us;
    row.matching_absolute_prefix_us = 120_000_000;
    const packetId = (hit) =>
      clockBaseline
        ? hit.damage_effect_id
        : result.report.metadata_catalog[hit.metadata_id].packet
            .damage_effect_id;
    const mix = (through) => {
      const hits = result.report.hit_receipts.filter(
        (hit) => hit.time_us <= through,
      );
      return {
        hits: hits.length,
        damage: hits.reduce((sum, hit) => sum + hit.rounded_damage, 0),
        packets: Object.fromEntries(
          [...new Set(hits.map(packetId))]
            .sort()
            .map((packet) => [
              packet,
              hits.filter((hit) => packetId(hit) === packet).length,
            ]),
        ),
        trace: Object.fromEntries(
          [...new Set(result.report.trace.map((event) => event.event_kind))]
            .sort()
            .map((kind) => [
              kind,
              result.report.trace.filter(
                (event) =>
                  event.event_kind === kind && event.time_us <= through,
              ).length,
            ]),
        ),
      };
    };
    row.absolute_prefix_mix = mix(120_000_000);
    row.complete_mix = mix(row.absolute_elapsed_us);
    row.raw_json_bytes = Buffer.byteLength(
      await exported(page, "#export-report-btn", true),
    );
    row.compact_json_bytes = Buffer.byteLength(JSON.stringify(result));
    const downloading = page.waitForEvent("download");
    await page.locator("#export-report-btn").click();
    await page.locator("#export-report-nter").click();
    const compressed = await downloading;
    row.compressed_report_bytes = fs.statSync(await compressed.path()).size;
    row.pause_records = result.report.timer_pauses?.length ?? 0;
    row.buff_definitions = result.report.buff_catalog?.length ?? 0;
    row.timer_definitions = result.report.timer_catalog?.length ?? 0;
    row.state_boundaries = result.report.state_timeline.length;
    await page.locator("#tab-sample").click();
    const slider = page.getByRole("slider", { name: "Sample time" });
    await slider.waitFor();
    row.seek = await slider.evaluate(async (element) => {
      const start = performance.now();
      for (let index = 0; index < 30; index++) {
        element.value = String((Number(element.max) * ((index * 7) % 30)) / 30);
        element.dispatchEvent(new Event("input", { bubbles: true }));
        await new Promise(requestAnimationFrame);
      }
      return { seeks: 30, wall_ms: performance.now() - start };
    });
    await page.locator("#tab-results").click();
    save();
  }
  receipt.checks.push(
    "Source-matched clock workloads: actual production Worker, 120-second absolute prefix mix, complete work, CPU/wall, retained memory, report encodings and absolute seeks",
  );
}

export async function throughputWorkloads({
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
}) {
  // This explicit, long development experiment has no ordinary acceptance
  // budget override. All ordinary workloads retain their existing limits.
  const text = fs.readFileSync(
    path.join(root, "presets/studio/zankou-insight.nte"),
    "utf8",
  );
  const startupProfile = process.argv.includes("--startup-profile");
  receipt.startup_profile = startupProfile;
  for (const label of startupProfile
    ? ["cold", "repeated"]
    : ["cold", "repeated", "edited", "replacement"]) {
    if (label === "replacement") {
      await page.reload();
      await page.waitForFunction(
        () => !document.querySelector("#run-btn")?.disabled,
      );
    }
    const authored =
      label === "edited" ? text + "\n# startup edited-source probe\n" : text;
    await source(page, authored);
    const transportBefore = await audit();
    const traceEvents = [];
    const collectTrace = (data) => traceEvents.push(...data.value);
    if (startupProfile) {
      browserCDP.on("Tracing.dataCollected", collectTrace);
      await browserCDP.send("Tracing.start", {
        categories: "v8,disabled-by-default-v8.wasm",
        transferMode: "ReportEvents",
      });
    }
    const cpuBefore = await cpu();
    const start = performance.now();
    await page.locator("#run-btn").click();
    if (startupProfile) {
      await page.waitForFunction(
        () => window.__throughputAudit.first_render_ms !== null,
      );
      const finished = new Promise((resolve) =>
        browserCDP.once("Tracing.tracingComplete", resolve),
      );
      await browserCDP.send("Tracing.end");
      await finished;
      browserCDP.off("Tracing.dataCollected", collectTrace);
      fs.writeFileSync(
        path.join(output, `startup-trace-${label}.json`),
        JSON.stringify({ traceEvents }),
      );
    }
    await page.waitForFunction(
      () =>
        document
          .querySelector("#run-status")
          ?.textContent.startsWith("Completed"),
      null,
      { timeout: 600000 },
    );
    const completed_ms = performance.now() - start;
    await page.evaluate(
      () =>
        new Promise((resolve) =>
          requestAnimationFrame(() => requestAnimationFrame(resolve)),
        ),
    );
    const rendered_ms = performance.now() - start;
    const cpuSeconds = (await cpu()) - cpuBefore;
    const result = await exported(page);
    assert.equal(
      result.report.engine_source_sha256,
      receipt.engine_source_sha256,
    );
    assert.equal(result.samples.length, 1000);
    assert.equal(result.compiled.input.source, authored);
    assert.equal(result.samples[0].seed, 42);
    assert.equal(result.samples.at(-1).seed, 1041);
    assert.ok(
      result.samples.every(
        (sample, index) =>
          sample.relative_elapsed_us === 120000000 &&
          sample.seed === 42 + index,
      ),
    );
    const transport = await audit();
    for (const field of ["messages", "bytes", "encode_ms", "post_ms"])
      transport[field] -= transportBefore[field];
    const timeline = await page.evaluate(() => ({
      ...window.__throughputAudit,
      hardware_concurrency: navigator.hardwareConcurrency,
      device_memory: navigator.deviceMemory,
    }));
    const heap = await heapUsage(pageCDP.send.bind(pageCDP));
    const { targetInfos } = await browserCDP.send("Target.getTargets");
    const workerHeaps = [];
    for (const target of targetInfos.filter(
      (target) =>
        target.type === "worker" && /worker-.*\.js(?:\?.*)?$/.test(target.url),
    )) {
      const excluded = targetInfos
        .filter((other) => other.targetId !== target.targetId)
        .map((other) => other.targetId);
      workerHeaps.push(await workerHeap(browserCDP, "", excluded));
    }
    const row = {
      name: label,
      source_sha256: sha(authored),
      completed_ms,
      completed_render_ms: rendered_ms,
      cpu_seconds: cpuSeconds,
      timeline,
      main_heap: heap,
      worker_heaps: workerHeaps,
      retained_memory_bytes: retainedMemory(heap, ...workerHeaps),
      transport,
      serialized_retention_bytes: Buffer.byteLength(JSON.stringify(result)),
      samples: result.samples,
      aggregate: result.aggregate,
    };
    receipt.runs.push(row);
    save();
  }
}
