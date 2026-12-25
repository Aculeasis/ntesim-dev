import assert from "node:assert/strict";
import path from "node:path";
import { offlineReportAcceptance } from "./browser_report_exports.mjs";
import { upgradedCache, source, completed } from "./browser_support.mjs";

export async function verifyOfflineUpgrade({
  page,
  receipt,
  output,
  small,
  server,
  context,
}) {
  // Real Service Worker directory-prefix install, upgrade isolation, offline cold reload and Worker execution.
  await page.evaluate(async () => {
    await caches.open("other-app-keep");
  });
  assert.equal(
    await page.locator("#update-app").count(),
    0,
    "First install is silent",
  );
  const originalPage = await page.evaluate(() => performance.timeOrigin);
  server.upgrade();
  await page.evaluate(() => window.dispatchEvent(new Event("focus")));
  await page.locator("#update-app").waitFor();
  assert.equal(await page.evaluate(() => performance.timeOrigin), originalPage);
  assert.ok(
    await page.evaluate(
      async () => !!(await navigator.serviceWorker.ready).waiting,
    ),
  );
  await page.screenshot({
    path: path.join(output, "update-390.png"),
    fullPage: true,
  });
  assert.ok(
    await page.evaluate(
      () => document.documentElement.scrollWidth <= innerWidth,
    ),
  );
  // Reloading before acceptance keeps the old build and re-offers the waiting update.
  await page.reload();
  await page.locator("#update-app").waitFor();
  const otherTab = await context.newPage();
  await otherTab.goto(server.url);
  await otherTab.locator("#update-app").waitFor();
  const otherOrigin = await otherTab.evaluate(() => performance.timeOrigin);
  await page.locator("#update-app").click();
  await page.waitForFunction(
    () =>
      !document.querySelector("#update-app") &&
      document.querySelector("#run-btn")?.disabled === false,
  );
  await upgradedCache(page);
  assert.equal(
    await page.locator("#script-input").inputValue(),
    small.replace("iteration=1000", "iteration=2"),
  );
  assert.equal(
    await otherTab.evaluate(() => performance.timeOrigin),
    otherOrigin,
  );
  await otherTab.locator("#update-app").click();
  await otherTab.waitForFunction(() => !document.querySelector("#update-app"));
  await otherTab.close();
  const inventory = await page.evaluate(async () => {
    const keys = await caches.keys(),
      name = keys.find((k) => k.startsWith("ntesim-offline-"));
    return {
      keys,
      urls: (await (await caches.open(name)).keys()).map((r) => r.url),
    };
  });
  assert.ok(inventory.keys.includes("other-app-keep"));
  assert.equal(
    inventory.keys.filter((k) => k.startsWith("ntesim-offline-")).length,
    1,
  );
  for (const kind of [
    ".wasm",
    ".css",
    "/licenses/runtime.txt",
    "/assets/artwork/",
  ])
    assert.ok(inventory.urls.some((url) => url.includes(kind)));
  assert.ok(
    inventory.urls.every((url) =>
      new URL(url).pathname.startsWith("/ntesim-dev/"),
    ),
  );
  assert.equal(
    await page.evaluate(
      async () => (await navigator.serviceWorker.ready).scope,
    ),
    server.url,
  );
  await context.setOffline(true);
  await page.reload();
  await page.waitForFunction(
    () => document.querySelector("#run-btn")?.disabled === false,
  );
  await page.waitForFunction(() => {
    const images = [...document.querySelectorAll(".character-portrait")];
    return (
      images.length > 0 &&
      images.every((image) => image.complete && image.naturalWidth > 0)
    );
  });
  assert.ok(
    await page.evaluate(async (urls) => {
      for (const url of urls) {
        const r = await fetch(url);
        if (!r.ok) return false;
      }
      return true;
    }, inventory.urls),
  );
  await page.locator("#run-btn").click();
  await completed(page);
  receipt.offline_assets = inventory.urls.length;
  await offlineReportAcceptance(page);
  receipt.checks.push(
    "Directory-prefix full offline inventory, explicit update/reload, waiting and multi-tab notice, mobile banner, cache isolation, offline cold reload and actual Worker/WASM execution",
  );
  await context.setOffline(false);
}

export async function verifyDegradedStartup({
  browser,
  build,
  errors,
  receipt,
  server,
  small,
}) {
  const denied = await browser.newContext();
  await denied.addInitScript(() => {
    Object.defineProperty(window, "localStorage", {
      get() {
        throw Error("blocked");
      },
    });
  });
  const deniedPage = await denied.newPage();
  await deniedPage.goto(server.url);
  await source(deniedPage, small.replace("iteration=1000", "iteration=2"));
  assert.match(
    await deniedPage.locator("#save-status").textContent(),
    /unavailable|could not be read/,
  );
  await deniedPage.locator("#run-btn").click();
  await completed(deniedPage);
  await denied.close();
  receipt.checks.push(
    "Storage getter failure preserves editing and actual execution",
  );
  const broken = await browser.newContext({ serviceWorkers: "block" });
  await broken.route("**/*.wasm", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/wasm",
      body: "corrupted stale asset",
    }),
  );
  const brokenPage = await broken.newPage();
  brokenPage.on("pageerror", (error) => errors.push(String(error)));
  await brokenPage.goto(server.url);
  await brokenPage
    .locator("#diagnostics")
    .filter({ hasText: /WebAssembly|wasm|magic word/ })
    .waitFor();
  assert.equal(await brokenPage.locator("#run-btn").isDisabled(), true);
  assert.equal(await brokenPage.locator(".team-card-loading").count(), 0);
  assert.equal(
    await brokenPage.locator("#team-cards").getAttribute("aria-busy"),
    "false",
  );
  assert.equal(
    await brokenPage.locator(".build-identity time").getAttribute("datetime"),
    build.build_started_at,
  );
  await broken.close();
  receipt.checks.push(
    "Corrupt WASM asset produces visible diagnostics and blocks Run",
  );
}
