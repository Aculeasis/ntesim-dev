import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import {
  pickerHeaderAcceptance,
  teamListAcceptance,
} from "./browser_team_list.mjs";
import { shareLinksAcceptance } from "./browser_share_links.mjs";
import { contrast, source } from "./browser_support.mjs";

export async function verifyWorkspace({
  page,
  receipt,
  server,
  site,
  buildFiles,
  output,
  root,
  browser,
}) {
  await page.locator("#tab-config").click();
  const workerFile = Object.keys(receipt.artifacts).find((file) =>
    /\/worker-.*\.js$/.test(file),
  );
  const wasmFile = Object.keys(receipt.artifacts).find(
    (file) => file.includes("ntesim_wasm_bg") && file.endsWith(".wasm"),
  );
  const workerURL = new URL(workerFile.replace("target/web/", ""), server.url);
  const wasmURL = new URL(wasmFile.replace("target/web/", ""), server.url);
  const build = JSON.parse(
    fs.readFileSync(path.join(site, "build-info.json")),
  ).studio_build;
  const repositoryLink = page.getByRole("link", {
    name: "GitHub repository",
    exact: true,
  });
  const sourceLink = page.getByRole("link", {
    name: `Build source: ${build.label}`,
    exact: true,
  });
  assert.equal(await repositoryLink.getAttribute("href"), build.repository_url);
  assert.equal(await sourceLink.getAttribute("href"), build.url);
  assert.equal(await sourceLink.getAttribute("title"), build.label);
  const instant = await page.evaluate(
    async ({ workerURL, wasmURL }) => {
      const worker = new Worker(workerURL, { type: "module" });
      let timeout;
      try {
        return await new Promise((resolve, reject) => {
          timeout = setTimeout(
            () =>
              reject(new Error("Timed out reading the served WASM version")),
            10000,
          );
          worker.onerror = (event) => reject(new Error(event.message));
          worker.onmessage = ({ data }) => {
            if (data.type === "SUCCESS") resolve(data.result.build_started_at);
            if (data.type === "ERROR") reject(new Error(data.error));
          };
          worker.postMessage({ id: 1, type: "VERSION", wasmSource: wasmURL });
        });
      } finally {
        clearTimeout(timeout);
        worker.terminate();
      }
    },
    { workerURL: workerURL.href, wasmURL: wasmURL.href },
  );
  assert.ok(Number.isFinite(Date.parse(instant)));
  await page.waitForFunction(
    (value) =>
      document.querySelector(".build-identity time")?.dateTime === value,
    instant,
  );
  assert.equal(
    await page.locator(".build-identity time").textContent(),
    await page.evaluate((value) => {
      const parts = Object.fromEntries(
        new Intl.DateTimeFormat("en-GB", {
          day: "2-digit",
          month: "2-digit",
          year: "2-digit",
          hour: "2-digit",
          minute: "2-digit",
          hourCycle: "h23",
        })
          .formatToParts(new Date(value))
          .map(({ type, value }) => [type, value]),
      );
      return `${parts.day}.${parts.month}.${parts.year} · ${parts.hour}:${parts.minute}`;
    }, instant),
  );
  await repositoryLink.focus();
  await page.keyboard.press("Tab");
  assert.equal(
    await sourceLink.evaluate((node) => node === document.activeElement),
    true,
  );
  assert.notEqual(
    await sourceLink.evaluate((node) => getComputedStyle(node).outlineStyle),
    "none",
  );
  await sourceLink.evaluate((node) => node.blur());
  for (const width of [1440, 390]) {
    await page.setViewportSize({ width, height: 1000 });
    if (width === 390) {
      const toggle = page.locator(".version-details summary");
      await toggle.focus();
      await page.keyboard.press("Enter");
      await repositoryLink.waitFor();
    }
    const sourceBounds = await page.locator(".build-source").boundingBox(),
      dateBounds = await page.locator(".build-identity time").boundingBox();
    assert.ok(Math.abs(sourceBounds.y - dateBounds.y) < 1);
    assert.ok(Math.abs(sourceBounds.height - dateBounds.height) < 1);
    assert.ok(
      Math.abs(dateBounds.x - sourceBounds.x - sourceBounds.width - 12) < 1,
    );
    assert.ok(
      await page.evaluate(
        () => document.documentElement.scrollWidth <= innerWidth,
      ),
    );
    await page
      .locator(".site-header")
      .screenshot({ path: path.join(output, `header-${width}.png`) });
    // Long refs remain title-inspectable and cannot expand the page.
    await sourceLink.evaluate((node) => {
      node.textContent = "release/".repeat(40);
    });
    assert.ok(
      await page.evaluate(
        () => document.documentElement.scrollWidth <= innerWidth,
      ),
    );
    await sourceLink.evaluate((node, label) => {
      node.textContent = label;
    }, build.label);
  }
  await page.setViewportSize({ width: 1440, height: 1000 });
  receipt.studio_build = build;
  receipt.checks.push(
    "Header source/repository links, keyboard focus, fixed local timestamp, desktop/390px long refs at /ntesim-dev/",
  );
  // Exercise every bundled image under a directory prefix, including off-screen search assets.
  const artworkFiles = buildFiles(path.join(site, "assets/artwork"));
  for (const file of artworkFiles) {
    assert.ok(
      await page.evaluate(
        async (url) => {
          const image = new Image();
          image.src = url;
          await image.decode();
          return image.naturalWidth > 0 && image.naturalHeight > 0;
        },
        new URL("assets/artwork/" + path.basename(file), server.url).href,
      ),
    );
  }
  receipt.checks.push(
    `${artworkFiles.length} bundled artwork images decoded under /ntesim-dev/`,
  );
  await page.screenshot({ path: path.join(output, "artwork.png") });
  await page.evaluate(async () => {
    await navigator.serviceWorker.ready;
  });
  await pickerHeaderAcceptance(page, output);
  await teamListAcceptance(page, root, output);
  receipt.checks.push(
    "Team list: all presets, native ranking, filters, keyboard, no simulation work and 390px layout",
  );
  await shareLinksAcceptance(browser, server.url, root);
  receipt.checks.push(
    "Share links: clipboard, 390px control, subpath open and reload, draft protection, stale and invalid navigation, card edits, error navigation and replay inspection",
  );
  await page.reload();
  await page.waitForFunction(
    () => document.querySelector("#run-btn")?.disabled === false,
  );
  return { build, workerURL, wasmURL };
}

export async function verifyNavigationAndImport({
  page,
  receipt,
  output,
  small,
}) {
  await page.locator("#tab-config").click();
  // Keyboard, dialog focus restoration, tooltips and all three views at 390px.
  await page.locator('#config [data-toggle="0"]').click();
  await page.locator("#settings-btn").focus();
  await page.keyboard.press("Enter");
  assert.equal(await page.locator("#setting-mode, #setting-crit").count(), 0);
  assert.ok(
    await page
      .locator("dialog[open]")
      .evaluate((d) => d.contains(document.activeElement)),
  );
  await page.keyboard.press("Escape");
  assert.equal(
    await page
      .locator("#settings-btn")
      .evaluate((e) => e === document.activeElement),
    true,
  );
  await page.locator("#settings-btn").focus();
  await page.keyboard.press("Tab");
  assert.ok(
    await page
      .locator("#tools-btn")
      .evaluate((e) => parseFloat(getComputedStyle(e).outlineWidth) >= 2),
  );
  await page.locator("#tab-config").focus();
  await page.keyboard.press("ArrowRight");
  assert.equal(
    await page.locator("#tab-results").getAttribute("aria-selected"),
    "true",
  );
  await page.keyboard.press("End");
  assert.equal(
    await page.locator("#tab-compare").getAttribute("aria-selected"),
    "true",
  );
  await page.keyboard.press("ArrowLeft");
  assert.equal(
    await page.locator("#tab-sample").getAttribute("aria-selected"),
    "true",
  );
  await page.getByRole("slider", { name: "Sample time" }).focus();
  await page.keyboard.press("End");
  assert.equal(
    await page
      .getByRole("slider", { name: "Sample time" })
      .evaluate((e) => e.value === e.max),
    true,
  );
  await page.locator("#tab-config").click();
  await page.locator("#team-cards .element-item").first().focus();
  await page.getByRole("tooltip").filter({ visible: true }).first().waitFor();
  await page.keyboard.press("Escape");
  await page.keyboard.press("Control+k");
  await page.locator("#reference-search").fill("attack");
  assert.ok((await page.locator("#reference-list button").count()) > 0);
  await page.keyboard.press("Escape");
  await page.locator("dialog[open]").waitFor({ state: "hidden" });
  receipt.contrast = await contrast(page, [
    "#run-btn",
    "#settings-btn",
    "#tools-btn",
    "#syntax-status",
    "#save-status",
  ]);
  assert.equal(
    await page.evaluate(
      () => getComputedStyle(document.documentElement).scrollBehavior,
    ),
    "auto",
  );
  await page.setViewportSize({ width: 390, height: 844 });
  for (const tab of ["config", "results", "sample", "compare"]) {
    await page.locator("#tab-" + tab).click();
    assert.ok(
      await page.evaluate(
        () => document.documentElement.scrollWidth <= innerWidth,
      ),
      `390px ${tab} overflow`,
    );
    await page.screenshot({
      path: path.join(output, `${tab}-390.png`),
      fullPage: true,
    });
  }
  receipt.checks.push(
    "Keyboard tabs, slider, dialog focus/Escape, search, focus tooltips, primary text contrast, reduced motion and 390px Simulator/Results/Replay/Compare",
  );
  await page.locator("#tab-config").click();
  await page.locator("#tools-btn").click();
  await page.locator("#import-input").setInputFiles({
    name: "oversize.nte",
    mimeType: "text/plain",
    buffer: Buffer.alloc(50000001, 32),
  });
  const importError = page.locator(
    '.share-link-notice[data-tone="error"] [role="alert"]',
  );
  await importError.waitFor();
  assert.match(await importError.textContent(), /50 MB/);
  await page.getByRole("button", { name: "Dismiss notification" }).click();
  await page.locator("#tools-btn").click();
  await page.locator("#import-input").setInputFiles({
    name: "bad.json",
    mimeType: "application/json",
    buffer: Buffer.from('{"source":false}'),
  });
  await importError.waitFor();
  assert.match(await importError.textContent(), /source/);
  await page.getByRole("button", { name: "Dismiss notification" }).click();
  await page.locator("#tools-btn").click();
  const imported = small.replace("iteration=1000", "iteration=2");
  await page.locator("#import-input").setInputFiles({
    name: "valid.json",
    mimeType: "application/json",
    buffer: Buffer.from(JSON.stringify({ source: imported })),
  });
  // The import menu closes after the asynchronous file read and draft replacement.
  await page.locator("#tools-dialog").waitFor({ state: "hidden" });
  const editor = page.locator("#script-input");
  assert.equal(await editor.inputValue(), imported);
  await editor.fill("options iteration=;");
  assert.equal(await page.locator("#run-btn").isDisabled(), true);
  await page.reload();
  assert.equal(await editor.inputValue(), "options iteration=;");
  await source(page, imported);
  receipt.checks.push(
    "50 MB import rejection, invalid JSON shape, valid source JSON, invalid draft preservation and blocked Run",
  );
}
