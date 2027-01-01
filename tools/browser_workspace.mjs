import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import {
  pickerHeaderAcceptance,
  teamListAcceptance,
} from "./browser_team_list.mjs";
import { shareLinksAcceptance } from "./browser_share_links.mjs";
import { completed, contrast, source } from "./browser_support.mjs";

export async function verifyStartup(browser, url, output) {
  const observations = [];
  for (const width of [1440, 900, 700, 390]) {
    const context = await browser.newContext({
      viewport: { width, height: 1000 },
      serviceWorkers: "block",
      reducedMotion: "reduce",
    });
    const entry = Promise.withResolvers();
    const engine = Promise.withResolvers();
    try {
      const page = await context.newPage();
      const errors = [];
      const requests = [];
      page.on("pageerror", (error) => errors.push(String(error)));
      page.on("request", (request) => {
        if (request.url().includes("ntesim_wasm_bg"))
          requests.push(request.url());
      });
      await page.route("**/assets/index-*.js", async (route) => {
        await entry.promise;
        await route.continue();
      });
      await page.route("**/*ntesim_wasm_bg*.wasm", async (route) => {
        await engine.promise;
        await route.continue();
      });
      const preloaded = page.waitForRequest((request) =>
        request.url().includes("ntesim_wasm_bg"),
      );
      await page.goto(url, { waitUntil: "commit" });
      // The engine must be requested even while the application JS is withheld.
      await preloaded;
      entry.resolve();
      await page.locator("#team-cards[aria-busy='true']").waitFor();
      assert.equal(await page.locator(".team-card-loading").count(), 4);
      assert.equal(
        await page.locator(".team-card-loading :is(button, a, input)").count(),
        0,
      );
      const bounds = () =>
        page.evaluate(() => {
          const grid = document
            .querySelector("#team-cards")
            .getBoundingClientRect();
          return {
            gridTop: grid.top,
            gridHeight: grid.height,
            editorTop: document
              .querySelector(".script-fold")
              .getBoundingClientRect().top,
            overflow: document.documentElement.scrollWidth > innerWidth,
          };
        });
      const loading = await bounds();
      if (width === 1440 || width === 390)
        await page.screenshot({
          path: path.join(output, `startup-loading-${width}.png`),
        });
      engine.resolve();
      await page.waitForFunction(
        () => document.querySelector("#run-btn")?.disabled === false,
      );
      await page.evaluate(
        () => new Promise((resolve) => requestAnimationFrame(resolve)),
      );
      const ready = await bounds();
      assert.ok(loading.gridHeight > 100);
      assert.ok(
        Math.abs(ready.gridHeight - loading.gridHeight) <= 1,
        `Team height changed at ${width}px: ${JSON.stringify({ loading, ready })}`,
      );
      assert.ok(
        Math.abs(ready.editorTop - loading.editorTop) <= 1,
        `Editor moved at ${width}px: ${JSON.stringify({ loading, ready })}`,
      );
      assert.equal(loading.overflow || ready.overflow, false);
      assert.equal(await page.locator(".team-card-loading").count(), 0);
      assert.equal(
        await page.locator("#team-cards").getAttribute("aria-busy"),
        "false",
      );
      const preload = page.locator('link[rel="preload"][as="fetch"]');
      assert.equal(await preload.count(), 1);
      assert.equal(await preload.getAttribute("type"), "application/wasm");
      assert.equal(await preload.getAttribute("crossorigin"), "");
      assert.deepEqual(requests, [
        new URL(await preload.getAttribute("href"), url).href,
      ]);
      assert.deepEqual(errors, []);
      observations.push({
        width,
        loading,
        ready,
        engineRequests: requests.length,
      });
    } finally {
      entry.resolve();
      engine.resolve();
      await context.close();
    }
  }
  return observations;
}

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
  await verifyBuildTooltip(page, root, output);
  receipt.checks.push(
    "Set tooltip: activation dismissal, modal focus restoration, fresh hover, keyboard focus and Escape; passive hints after mouse click and touch",
  );
  await verifyBuildModifiers(page, output);
  receipt.checks.push(
    "Added stats tabs: static Added heading, default stats, nested modifiers, cross-tab draft, apply/cancel, explicit zero and mobile layout",
  );
  await page.reload();
  await page.waitForFunction(
    () => document.querySelector("#run-btn")?.disabled === false,
  );
  return { build, workerURL, wasmURL };
}

export async function verifyBuildModifiers(page, output) {
  const script = `# modifier editor preserves this comment
options stop=victory crit=fixed;
mint char lvl=80/80 awakening=0 talent=8;
mint add stats hp=100;
target hp=10000000 def=1080 resist%=0.2;
active mint; mint attack;
`;
  await source(page, script);
  const input = page.locator("#script-input");
  const trigger = page.getByRole("button", {
    name: "Edit Mint weapon",
    exact: true,
  });
  const dialog = page.locator("#build-dialog");
  const topTab = (name) =>
    dialog.locator(".build-tabs").getByRole("button", { name, exact: true });
  const additions = dialog.getByRole("region", {
    name: "Added stats",
    exact: true,
  });
  const tab = (name) =>
    additions
      .locator(".added-stats-tabs")
      .getByRole("button", { name, exact: true });
  const modifier = (name) => dialog.locator(`[name="${name}"]`);
  const layout = () =>
    dialog.evaluate((node) => {
      const rect = (element) => {
        const { x, y, width, height } = element.getBoundingClientRect();
        return [x, y, width, height];
      };
      return {
        dialog: rect(node),
        tabs: rect(node.querySelector(".build-tabs")),
        footer: rect(node.querySelector(".build-submit")),
        contentHeight: node.querySelector("#build-form").scrollHeight,
        headerHeight: node.querySelector(".added-stats > header").offsetHeight,
      };
    });
  const open = async () => {
    await trigger.click();
    assert.equal(
      await topTab("Edit build").getAttribute("aria-pressed"),
      "true",
    );
    assert.equal(await topTab("modifiers").count(), 0);
    assert.equal(await tab("stats").getAttribute("aria-pressed"), "true");
    assert.equal(
      await additions.getByRole("button", { name: /^Added/ }).count(),
      0,
    );
    assert.equal(
      await additions.locator("header > strong").first().textContent(),
      "Added",
    );
    assert.equal(
      await additions
        .locator("header strong")
        .filter({ hasText: /^Added stats$|^Resistance penetration$/ })
        .count(),
      0,
    );
    assert.equal(await modifier("hp").isVisible(), true);
    assert.equal(await modifier("summon_damage_bonus").isVisible(), false);
    await tab("stats").scrollIntoViewIfNeeded();
    const before = await layout();
    await tab("modifiers").click();
    assert.deepEqual(
      await layout(),
      before,
      "Switching to modifiers must not resize the dialog or move its controls",
    );
    await tab("stats").click();
    assert.deepEqual(
      await layout(),
      before,
      "Switching back to stats must preserve the dialog layout",
    );
    await tab("modifiers").click();
    assert.equal(await dialog.locator("#build-level").isVisible(), true);
    assert.equal(await modifier("hp").isVisible(), false);
    assert.equal(
      await additions
        .getByText(
          /Permanent additions|Blank channels inherit|Leave blank to omit/,
        )
        .count(),
      0,
    );
  };
  await open();
  const penetration = additions.getByRole("heading", {
    name: "Resistance penetration",
    exact: true,
  });
  await penetration.focus();
  const hint = dialog.getByRole("tooltip");
  await hint.waitFor();
  assert.match(await hint.textContent(), /overrides All types/);
  await modifier("burst_damage_bonus").fill("30");
  await hint.waitFor({ state: "hidden" });
  await modifier("summon_damage_bonus").fill("15");
  await modifier("resistance_penetration").fill("25");
  await modifier("mental_penetration").fill("0");
  await tab("stats").click();
  assert.equal(await modifier("summon_damage_bonus").isVisible(), false);
  assert.equal(
    await dialog
      .locator(".added-stats [name=summon_damage_bonus]:visible")
      .count(),
    0,
  );
  await modifier("hp").fill("200");
  await topTab("Stats").click();
  await topTab("Edit build").click();
  await tab("stats").click();
  await tab("modifiers").click();
  assert.equal(await modifier("mental_penetration").inputValue(), "0");
  assert.equal(await modifier("burst_damage_bonus").inputValue(), "30");
  await dialog.getByRole("button", { name: "Cancel", exact: true }).click();
  assert.equal(await input.inputValue(), script);

  await open();
  assert.equal(await modifier("burst_damage_bonus").inputValue(), "");
  await modifier("burst_damage_bonus").fill("30");
  await modifier("resistance_penetration").fill("25");
  await modifier("mental_penetration").fill("0");
  await tab("stats").click();
  await modifier("hp").fill("200");
  await tab("modifiers").click();
  await topTab("Stats").click();
  await topTab("Edit build").click();
  assert.equal(await tab("modifiers").getAttribute("aria-pressed"), "true");
  await dialog.locator(".run-button").click();
  const applied = await input.inputValue();
  assert.match(applied, /# modifier editor preserves this comment/);
  assert.match(applied, /burst_dmg%=0\.3/);
  assert.match(applied, /resist_pen%=0\.25/);
  assert.match(applied, /mental_pen%=0/);
  assert.match(applied, /hp=200/);
  assert.ok(applied.endsWith("active mint; mint attack;\n"));
  await open();
  assert.equal(await modifier("mental_penetration").inputValue(), "0");
  await modifier("mental_penetration").fill("");
  await tab("stats").click();
  await dialog.locator(".run-button").click();
  assert.doesNotMatch(await input.inputValue(), /mental_pen%/);

  const viewport = page.viewportSize();
  try {
    for (const [width, height] of [
      [1440, 1200],
      [700, 900],
      [390, 844],
    ]) {
      await page.setViewportSize({ width, height });
      await open();
      assert.ok(await modifier("chaos_penetration").isVisible());
      await modifier("mental_penetration").scrollIntoViewIfNeeded();
      assert.equal(
        await dialog.evaluate(
          (node) => node.scrollWidth <= node.clientWidth + 1,
        ),
        true,
      );
      await page.screenshot({
        path: path.join(
          output,
          width === 390
            ? "build-modifiers-mobile.png"
            : `build-modifiers-${width}.png`,
        ),
      });
      await dialog.getByRole("button", { name: "Cancel", exact: true }).click();
    }
  } finally {
    if (viewport) await page.setViewportSize(viewport);
  }
}

export async function verifyBuildTooltip(page, root, output) {
  const preset = fs.readFileSync(
    path.join(root, "presets/studio/akane-stain.nte"),
    "utf8",
  );
  await source(page, preset);
  const trigger = page.getByRole("button", {
    name: "Edit Akane Rin set",
    exact: true,
  });
  const tooltip = page.locator(".floating-card-tooltip");
  const dialog = page.locator("#build-dialog");
  const shown = async () => {
    await tooltip.waitFor();
    assert.equal(await tooltip.textContent(), "Street Boxer");
    assert.equal(await tooltip.getAttribute("role"), "tooltip");
    assert.equal(
      await trigger.getAttribute("aria-describedby"),
      await tooltip.getAttribute("id"),
    );
  };
  const dismissed = async () => {
    // Closing the dialog restores focus synchronously and then renders the tooltip.
    await page.evaluate(() => new Promise(requestAnimationFrame));
    assert.equal(await tooltip.count(), 0, "No stale tooltip after activation");
    assert.equal(await trigger.getAttribute("aria-describedby"), null);
    assert.ok(
      await trigger.evaluate((node) => node === document.activeElement),
    );
  };

  await page.mouse.move(0, 0);
  await trigger.hover();
  await shown();
  await trigger.click();
  await dialog.waitFor();
  await tooltip.waitFor({ state: "hidden" });
  await dialog
    .locator(".build-tabs")
    .getByRole("button", { name: "Stats", exact: true })
    .click();
  await dialog.getByRole("button", { name: "Close", exact: true }).click();
  await dialog.waitFor({ state: "hidden" });
  await dismissed();
  await page.screenshot({
    path: path.join(output, "set-tooltip-dismissed.png"),
  });

  // Restored focus must not prevent a genuine new hover or keyboard focus.
  await trigger.hover();
  await shown();
  await page.mouse.move(0, 0);
  await tooltip.waitFor({ state: "hidden" });
  await page.keyboard.press("Tab");
  await page.keyboard.press("Shift+Tab");
  await shown();
  assert.notEqual(
    await trigger.evaluate((node) => getComputedStyle(node).outlineStyle),
    "none",
  );
  await page.keyboard.press("Escape");
  await dismissed();
  await page.keyboard.press("Enter");
  await dialog.waitFor();
  await tooltip.waitFor({ state: "hidden" });
  await page.keyboard.press("Escape");
  await dialog.waitFor({ state: "hidden" });
  await dismissed();

  // Modal removal can synthesize pointerenter even when the pointer has not moved.
  await trigger.hover();
  await shown();
  await trigger.click();
  await dialog.waitFor();
  await page.keyboard.press("Escape");
  await dialog.waitFor({ state: "hidden" });
  await dismissed();
  await page.mouse.move(0, 0);
  await trigger.hover();
  await shown();
  await page.mouse.move(0, 0);
  await tooltip.waitFor({ state: "hidden" });
  await page.keyboard.press("Shift+Tab");
  await tooltip.waitFor();
  assert.equal(await tooltip.textContent(), "Lakshana");
  await page.keyboard.press("Escape");
  await tooltip.waitFor({ state: "hidden" });

  // Informational hints have no action to dismiss their tooltip on click.
  const element = page.locator(".character-card .element-item.hint").first();
  await element.locator("img").click();
  await tooltip.waitFor();
  assert.equal(await tooltip.textContent(), "Lakshana");
  assert.equal(
    await element.getAttribute("aria-describedby"),
    await tooltip.getAttribute("id"),
  );
  await page.keyboard.press("Escape");
  await tooltip.waitFor({ state: "hidden" });

  const touchContext = await page
    .context()
    .browser()
    .newContext({
      viewport: { width: 390, height: 844 },
      hasTouch: true,
      reducedMotion: "reduce",
    });
  try {
    const touchPage = await touchContext.newPage();
    await touchPage.goto(page.url());
    await touchPage.waitForFunction(
      () => document.querySelector("#run-btn")?.disabled === false,
    );
    await source(touchPage, preset);
    const touchElement = touchPage
      .locator(".character-card .element-item.hint")
      .first();
    const touchTooltip = touchPage.locator(".floating-card-tooltip");
    for (let attempt = 0; attempt < 2; attempt++) {
      await touchElement.locator("img").tap();
      await touchTooltip.waitFor();
      assert.equal(await touchTooltip.textContent(), "Lakshana");
      assert.ok(
        await touchElement.evaluate((node) => node === document.activeElement),
      );
      assert.equal(
        await touchElement.getAttribute("aria-describedby"),
        await touchTooltip.getAttribute("id"),
      );
      await touchPage.locator("#tab-config").tap();
      await touchTooltip.waitFor({ state: "hidden" });
      assert.equal(await touchElement.getAttribute("aria-describedby"), null);
    }
  } finally {
    await touchContext.close();
  }
}

export async function verifyReplayPlayer(page) {
  const player = page.getByRole("group", { name: "Playback controls" });
  const slider = player.getByRole("slider", { name: "Sample time" });
  const cursor = await slider.inputValue();
  assert.equal(await player.count(), 1);
  const expandedHeight = (await player.boundingBox()).height;
  await player.getByRole("button", { name: "Collapse player" }).press("Enter");
  assert.ok((await player.boundingBox()).height < expandedHeight);
  assert.ok(
    await player.getByRole("button", { name: "Play sample" }).isVisible(),
  );
  assert.ok(await slider.isHidden());
  await player.getByRole("button", { name: "Expand player" }).press("Enter");
  assert.equal(await slider.inputValue(), cursor);
  const left = (await player.getAttribute("data-left")) === "true";
  for (const next of [!left, left]) {
    const side = next ? "left" : "right";
    const move = player.getByRole("button", {
      name: "Move player to the " + side,
    });
    assert.ok(
      await move.evaluate((el) => el.nextElementSibling.id === "load-sample"),
    );
    await move.press("Enter");
    assert.equal(await player.getAttribute("data-left"), String(next));
    assert.ok(
      await player.evaluate((el, side) => {
        const rect = el.getBoundingClientRect();
        const right = innerWidth - rect.right;
        return side === "left" ? rect.left <= right : right <= rect.left;
      }, side),
    );
    assert.equal(await slider.inputValue(), cursor);
  }
  const state = page.locator(".combat-state");
  const pinned = state.locator('button.state-row[aria-pressed="true"]');
  const actor = state.locator("button.state-row:not(.state-target)").first();
  const target = state.locator("button.state-target").first();
  const details = state.locator(".replay-inspector h3").first();
  const initial = await details.textContent();
  assert.equal(await pinned.count(), 0);
  await actor.press("Enter");
  assert.equal(await actor.getAttribute("aria-pressed"), "true");
  await actor.press("Enter");
  assert.equal(await pinned.count(), 0);
  assert.equal(await details.textContent(), initial);
  await target.press("Enter");
  assert.equal(await pinned.count(), 1);
  assert.equal(await target.getAttribute("aria-pressed"), "true");
  assert.match(await details.textContent(), /^Target 1/);
  await target.press("Space");
  assert.equal(await pinned.count(), 0);
  assert.equal(await details.textContent(), initial);
  const stat = state.locator(".state-stats .hint").first();
  await stat.hover();
  const tooltip = page.locator(".floating-card-tooltip");
  await tooltip.waitFor();
  await page.locator("#combat-timeline").dispatchEvent("scroll");
  assert.ok(await tooltip.isVisible());
  await page.keyboard.press("Escape");
  await tooltip.waitFor({ state: "hidden" });
  const sections = page.locator("#sample-view .replay-section");
  assert.equal(await sections.count(), 4);
  for (const section of await sections.all()) {
    const toggle = section.locator(".replay-collapse");
    await toggle.focus();
    await toggle.press("Enter");
    assert.equal(await toggle.getAttribute("aria-expanded"), "false");
    assert.equal(await section.locator(".replay-strip").count(), 1);
  }
  assert.equal(
    await page
      .locator(
        "#combat-replay, .rotation-lanes, .combat-state, #combat-timeline",
      )
      .count(),
    0,
  );
  assert.equal(await player.isVisible(), true);
  for (const section of await sections.all()) {
    const toggle = section.locator(".replay-collapse");
    await toggle.press("Space");
    assert.equal(await toggle.getAttribute("aria-expanded"), "true");
  }
  assert.equal(await slider.inputValue(), cursor);
  assert.equal(
    await player.getByRole("button", { name: /^(Float|Dock) player$/ }).count(),
    0,
  );
  const time = player.locator(".replay-time");
  const seed = player.locator("#sample-seed");
  const loaded = await seed.inputValue();
  const [selected] = await seed.selectOption({ index: 1 });
  assert.notEqual(selected, loaded);
  const marker = page.locator(".rotation-legend input").nth(1);
  const checked = await marker.isChecked();
  await marker.setChecked(!checked);
  const relative = (await time.getAttribute("aria-pressed")) === "true";
  const clocks = await time.textContent();
  for (const next of [!relative, relative]) {
    await player
      .getByRole("button", {
        name: next ? "Switch to relative time" : "Switch to absolute time",
      })
      .click();
    assert.equal(await time.getAttribute("aria-pressed"), String(next));
    assert.equal(await marker.isChecked(), !checked);
    assert.equal(await time.textContent(), clocks);
    assert.equal(await slider.inputValue(), await slider.getAttribute("max"));
  }
  await marker.setChecked(checked);
  await page.evaluate(() =>
    window.scrollTo({
      top: document.body.scrollHeight,
      behavior: "instant",
    }),
  );
  assert.ok(
    await player.evaluate((el) => {
      const rect = el.getBoundingClientRect();
      return (
        getComputedStyle(el).position === "fixed" &&
        rect.left >= 0 &&
        rect.right <= innerWidth &&
        rect.bottom <= innerHeight &&
        el.scrollWidth <= el.clientWidth &&
        rect.top >=
          document.querySelector("#combat-timeline").getBoundingClientRect()
            .bottom
      );
    }),
  );
  await page.locator("#tab-results").click();
  assert.equal(await player.isVisible(), false);
  await page.locator("#tab-sample").click();
  assert.equal(await slider.inputValue(), cursor);
  assert.equal(await seed.inputValue(), selected);
  assert.match(
    await player.locator(".replay-sample label").innerText(),
    /Loaded/,
  );
  await seed.selectOption(loaded);
}

export async function verifyReplayTargets(page) {
  await source(
    page,
    `options iteration=1 stop=victory crit=fixed;
    haniel char lvl=80/80 awakening=0 talent=1;
    haniel add weapon=fork_policerat refine=1;
    hathor char lvl=80/80 awakening=[3] talent=1;
    target hp=1 def=0 resist%=0 boss=false;
    target hp=700 def=0 resist%=0 boss=false;
    target hp=1400 def=0 resist%=0 boss=true;
    active haniel; haniel attack:5; wait(10);`,
  );
  await page.locator("#run-btn").click();
  await completed(page);
  await page.locator("#tab-sample").click();
  const state = page.locator(".combat-state");
  const actors = state.locator("button.state-row:not(.state-target)");
  const select = state.getByLabel("Bonus target");
  const slider = page.getByRole("slider", { name: "Sample time" });
  await slider.fill("0");
  await select.selectOption("2");
  await actors.nth(1).press("Enter");
  assert.equal(await select.inputValue(), "2");
  await state.locator("button.state-target").first().press("Enter");
  assert.equal(await select.count(), 0);
  await actors.first().press("Enter");
  assert.equal(await select.inputValue(), "2");
  await select.selectOption("1");
  await slider.fill("300000");
  assert.deepEqual(await select.locator("option").allTextContents(), [
    "Target 2",
    "Target 3",
  ]);
  assert.equal(await select.inputValue(), "1");
  await slider.fill("600000");
  assert.equal(await select.count(), 0);
  assert.match(
    await state.locator(".replay-inspector").innerText(),
    /\+15% DMG · Boss/,
  );
  await slider.press("End");
  assert.equal(await select.count(), 0);
  assert.equal(await state.locator(".state-target-bonus").count(), 0);
  await slider.fill("0");
  assert.equal(await select.inputValue(), "1");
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
    assert.equal(await page.locator("#run-btn").isVisible(), tab !== "compare");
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
    if (tab === "sample") await verifyReplayPlayer(page);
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
  await verifyReplayTargets(page);
  await source(page, imported);
  receipt.checks.push(
    "Replay target selection across pinned rows, deaths and rewind",
    "50 MB import rejection, invalid JSON shape, valid source JSON, invalid draft preservation and blocked Run",
  );
}
