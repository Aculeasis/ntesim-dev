import assert from "node:assert/strict";
import path from "node:path";
import { mkdirSync, readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { serve, upgradedCache } from "./browser_support.mjs";

const code = process.argv[2];
assert.match(code ?? "", /^[a-z]{2,3}(-[A-Za-z0-9]+)*$/);
const { chromium } = await import(
  pathToFileURL(
    path.resolve(
      process.env.NTESIM_PLAYWRIGHT_MODULE ||
        "cache/browser-tools/node_modules/playwright/index.mjs",
    ),
  )
);
const browser = await chromium.launch({
  executablePath: process.env.NTESIM_BROWSER_EXECUTABLE,
  channel: process.env.NTESIM_BROWSER_EXECUTABLE
    ? undefined
    : process.env.NTESIM_BROWSER_CHANNEL || "chrome",
  headless: true,
});
const site = await serve(path.resolve("target/web"));
const dir = "cache/localization/" + code;
mkdirSync(dir, { recursive: true });
try {
  const page = await browser.newPage({
    locale: code,
    viewport: { width: 1366, height: 850 },
  });
  page.setDefaultTimeout(10000);
  const errors = [];
  page.on("pageerror", (e) => errors.push(e.message));
  const requests = [];
  page.context().on("request", (req) => {
    if (req.url().includes("/assets/locale-")) requests.push(req.url());
  });
  await page.goto(site.url);
  await page.waitForSelector("#run-btn:enabled");
  await page.evaluate(async () => {
    await navigator.serviceWorker.ready;
  });
  const pick = page.locator(".language-picker"),
    source = page.locator("#script-input");
  const original = await source.inputValue();
  assert.equal(await pick.getAttribute("title"), "English");
  assert.deepEqual(requests, []);
  assert.equal(
    await page.evaluate(async () => {
      for (const name of await caches.keys()) {
        const entries = await (await caches.open(name)).keys();
        if (entries.some((entry) => entry.url.includes("/assets/locale-")))
          return true;
      }
      return false;
    }),
    false,
    "The initial offline cache must omit optional languages",
  );
  async function switchTo(lang) {
    await pick.click();
    const menu = page.locator(".language-options");
    const selected = menu.locator('button[aria-pressed="true"]');
    assert.equal(
      await selected.getAttribute("lang"),
      await page.locator("html").getAttribute("lang"),
    );
    await menu.locator('button[lang="' + lang + '"]').click();
    await page.waitForFunction(
      (c) => document.documentElement.lang === c,
      lang,
    );
  }
  async function inspect(name) {
    await page.screenshot({ path: dir + "/" + name + ".png" });
    assert.ok(
      await page.evaluate(
        () => document.documentElement.scrollWidth <= innerWidth,
      ),
      name,
    );
  }
  await pick.click();
  const menu = page.locator(".language-options");
  for (const language of ["en", code])
    assert.equal(
      await menu.locator('button[lang="' + language + '"] svg').count(),
      1,
    );
  await menu.screenshot({ path: dir + "/languages.png" });
  await page.keyboard.press("ArrowDown");
  assert.equal(
    await menu.locator("button:focus").getAttribute("aria-pressed"),
    "false",
  );
  await page.keyboard.press("Escape");
  assert.ok(await pick.evaluate((button) => button === document.activeElement));
  await switchTo(code);
  assert.equal(await source.inputValue(), original);
  const ui = JSON.parse(
    readFileSync("web/src/locales/" + code + "/ui.json", "utf8"),
  );
  assert.equal(await page.locator("#settings-btn").innerText(), ui.Settings);
  await inspect("desktop");
  await page.locator("#settings-btn").click();
  await page
    .locator("#settings-dialog")
    .getByText(ui["Options guide"], { exact: true })
    .click();
  await page.waitForSelector("#dsl-options:focus");
  const guide = page.locator("#language-dialog");
  const term = (await guide.locator("#dsl-options").innerText()).trim();
  const translated = readFileSync("docs/" + code + ".NTE_DSL.md", "utf8");
  assert.equal(
    term,
    translated.match(/<a id="options"><\/a>\s+## (.+)/)[1].trim(),
  );
  await guide.locator("input[type=search]").fill(term);
  await guide.locator(".dsl-search button:enabled").first().waitFor();
  await inspect("guide");
  await page.keyboard.press("Escape");
  await page.keyboard.press("Escape");
  await page.setViewportSize({ width: 360, height: 800 });
  await inspect("mobile");
  await page.setViewportSize({ width: 1366, height: 850 });
  const sample = readFileSync("docs/NTE_DSL.md", "utf8")
    .match(/\x60{3}nte\r?\n([\s\S]+?)\x60{3}/)[1]
    .trim();
  await source.fill(sample);
  await page.locator("#run-btn").click();
  await page.locator("#tab-results:enabled").click();
  await inspect("results");
  await page.locator("#damage-timeline .chart-point").first().press("Enter");
  const note = page.locator(".interval-note");
  await note.waitFor();
  assert.ok((await note.innerText()).includes(ui["Timeline selection · Seed"]));
  const time = page.locator(".replay-player input[type=range]");
  await time.focus();
  await time.press("End");
  const position = await time.inputValue();
  assert.ok(Number(position) > 0);
  await switchTo("en");
  assert.ok((await note.innerText()).includes("Timeline selection · Seed"));
  assert.equal(await time.inputValue(), position);
  await switchTo(code);
  await inspect("replay");
  await page.locator("#tab-config").click();
  await page.locator("#tools-btn").click();
  await page.locator("#import-report-input").setInputFiles({
    name: "broken.json",
    mimeType: "application/json",
    buffer: Buffer.from("{"),
  });
  const alert = page.locator('.share-link-notice [role="alert"]');
  const invalid = "Damaged report: invalid report JSON.";
  const importError = "Could not load “{0}” as a report. {1}";
  const localized = ui[importError]
    .replace("{0}", "broken.json")
    .replace("{1}", ui[invalid]);
  assert.equal(await alert.innerText(), localized);
  await switchTo("en");
  assert.equal(
    await alert.innerText(),
    `Could not load “broken.json” as a report. ${invalid}`,
  );
  await switchTo(code);
  assert.equal(await alert.innerText(), localized);
  assert.equal(await source.inputValue(), sample);
  assert.equal(
    await page.evaluate(() => localStorage.getItem("ntesim.language")),
    code,
  );

  // Restore a saved preference before the first worker has installed its cache.
  const cold = await browser.newPage();
  cold.setDefaultTimeout(10000);
  await cold.addInitScript(
    (lang) => localStorage.setItem("ntesim.language", lang),
    code,
  );
  await cold.goto(site.url);
  const ready = 'html[lang="' + code + '"] #run-btn:enabled';
  await cold.waitForSelector(ready);
  await cold.waitForFunction(async () => {
    const chunk = performance
      .getEntriesByType("resource")
      .find((e) => e.name.includes("/assets/locale-"));
    return chunk && !!(await caches.match(chunk.name));
  });

  // An unavailable pack must not replace the previous working preference.
  const unavailable = await browser.newPage({ serviceWorkers: "block" });
  unavailable.setDefaultTimeout(10000);
  await unavailable.route("**/assets/locale-*.js", (route) => route.abort(), {
    times: 1,
  });
  await unavailable.goto(site.url);
  await unavailable.locator(".language-picker").click();
  await unavailable
    .locator('.language-options button[lang="' + code + '"]')
    .click();
  await unavailable.locator('.language-choice [role="alert"]').waitFor();
  assert.equal(await unavailable.locator("html").getAttribute("lang"), "en");
  assert.equal(
    await unavailable.evaluate(() => localStorage.getItem("ntesim.language")),
    null,
  );
  // Retry without reloading the document or losing the current run.
  await unavailable.locator(".language-picker").click();
  await unavailable
    .locator('.language-options button[lang="' + code + '"]')
    .click();
  await unavailable.waitForSelector(ready);
  assert.equal(
    await unavailable.locator('.language-choice [role="alert"]').count(),
    0,
  );

  // Installing a new app version should preserve unchanged cached language files.
  site.upgrade();
  await cold.evaluate(async () => {
    await (await navigator.serviceWorker.ready).update();
  });
  await cold.locator("#update-app").waitFor();

  // Context offline emulation alone can leave a service worker with network access.
  await site.close();
  await cold.locator("#update-app").click();
  await cold.waitForFunction(() => !document.querySelector("#update-app"));
  await upgradedCache(cold);
  for (const tab of [page, cold]) {
    await tab.reload();
    await tab.waitForSelector(ready);
  }
  assert.deepEqual(errors, []);
  console.log(
    "Verified language selection, guide, run, replay and offline reload. Screenshots in " +
      dir,
  );
} finally {
  await browser.close();
  await site.close();
}
