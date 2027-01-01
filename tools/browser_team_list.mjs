import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";

export async function teamListAcceptance(page, root, output) {
  const presets = JSON.parse(
    fs.readFileSync(path.join(root, "web/src/generated/script-presets.json")),
  );
  const catalog = JSON.parse(
    fs.readFileSync(path.join(root, "web/src/generated/team-list.json")),
  ).entries;
  const entries = catalog.filter((entry) => entry.actors.length > 1);
  const solos = catalog.filter((entry) => entry.actors.length === 1);
  const mode = (name) =>
    page.getByRole("button", { name, exact: true }).click();
  const characters = JSON.parse(
    fs.readFileSync(path.join(root, "web/src/generated/catalog.json")),
  ).characters;
  const characterId = (name) => characters.find((c) => c.name === name).id;
  const sortTeams = (list) =>
    [...list].sort((a, b) => {
      if (a.dps.status !== b.dps.status)
        return a.dps.status === "ready" ? -1 : 1;
      const diff =
        a.dps.status === "ready" && b.dps.status === "ready"
          ? b.dps.mean - a.dps.mean
          : 0;
      return diff || a.id.localeCompare(b.id);
    });
  const matching = (include = [], exclude = []) =>
    sortTeams(
      entries.filter(
        (entry) =>
          include.every((name) =>
            entry.actors.some((a) => a.character_id === characterId(name)),
          ) &&
          exclude.every((name) =>
            entry.actors.every((a) => a.character_id !== characterId(name)),
          ),
      ),
    ).map((entry) => entry.id);
  const original = await page.locator("#script-input").inputValue();
  const audit = () =>
    page.evaluate(() => ({
      workers: window.__browserAudit.workers,
      messages: window.__browserAudit.messages,
    }));
  const before = await audit();
  const open = () => page.locator("#team-list-btn").click();
  const navigation = await page.evaluate(() => {
    const nav = document
      .querySelector(".studio-navigation")
      .getBoundingClientRect();
    const tabs = document.querySelector(".view-tabs").getBoundingClientRect();
    const button = document
      .querySelector("#team-list-btn")
      .getBoundingClientRect();
    const scripts = document
      .querySelector("#scripts-btn")
      .getBoundingClientRect();
    return {
      navLeft: nav.left,
      tabsLeft: tabs.left,
      gap: scripts.left - button.right,
      rightInset: nav.right - scripts.right,
    };
  });
  assert.ok(
    Math.abs(navigation.tabsLeft - navigation.navLeft) <= 1,
    "View tabs stay left aligned",
  );
  assert.ok(
    navigation.gap >= 0 &&
      navigation.gap <= 12 &&
      Math.abs(navigation.rightInset) <= 1,
    "Team list sits beside My scripts at the right edge",
  );
  await page.screenshot({
    path: path.join(output, "team-list-navigation.png"),
  });
  const rows = page.locator(".team-list-row");
  const filter = (name) => page.locator(`[data-filter=${name}]`).click();
  const portrait = (name) =>
    page.locator("#roster-picker").getByRole("button", { name, exact: true });
  const ids = () =>
    rows.evaluateAll((nodes) => nodes.map((node) => node.dataset.teamId));
  await open();
  const headerCenters = await page
    .locator(".team-list-header")
    .evaluate((header) =>
      [...header.children].map((node) => {
        const rect = node.getBoundingClientRect();
        return rect.top + rect.height / 2;
      }),
    );
  assert.ok(
    Math.max(...headerCenters) - Math.min(...headerCenters) <= 1,
    "Team list header controls share a vertical center",
  );
  assert.equal(await rows.count(), entries.length);
  assert.equal(
    await page
      .locator(
        '[data-team-id="s4"], [data-team-id="s5"], .team-list-row details',
      )
      .count(),
    0,
  );
  assert.equal(await page.locator("#preset-select").count(), 0);
  assert.deepEqual(
    await ids(),
    sortTeams(entries).map((e) => e.id),
  );
  assert.equal(
    await page.locator(".team-row-cards .compact-character").count(),
    entries.length * 4,
  );
  assert.equal(
    await page
      .locator(".team-list-row button button, .team-list-row button summary")
      .count(),
    0,
  );
  const copy = rows.first().locator(".team-row-copy");
  const expectedLink = new URL(
    `#t/${await rows.first().getAttribute("data-team-id")}`,
    page.url(),
  ).href;
  await page.evaluate(() => {
    Object.defineProperty(navigator, "clipboard", {
      configurable: true,
      value: { writeText: async (value) => (window.__copiedTeamLink = value) },
    });
  });
  try {
    await copy.press("Enter");
    await page.getByText("Link copied", { exact: true }).waitFor();
    assert.equal(
      await page.evaluate(() => window.__copiedTeamLink),
      expectedLink,
    );
    await mode("Solo DPS");
    await copy.click();
    assert.equal(
      await page.evaluate(() => window.__copiedTeamLink),
      new URL(`#t/${sortTeams(solos)[0].id}`, page.url()).href,
    );
    await mode("Teams");
    await page.evaluate(() => {
      navigator.clipboard.writeText = () =>
        Promise.reject(new Error("Clipboard denied"));
    });
    await copy.click();
    assert.equal(
      await page.getByLabel("Share link", { exact: true }).inputValue(),
      expectedLink,
    );
    assert.equal(await page.locator("#team-list-dialog[open]").count(), 1);
    assert.equal(await page.locator("#script-input").inputValue(), original);
    await page.getByRole("button", { name: "Dismiss notification" }).click();
    await page
      .getByLabel("Share link", { exact: true })
      .waitFor({ state: "hidden" });
  } finally {
    await page.evaluate(() => {
      delete navigator.clipboard;
      delete window.__copiedTeamLink;
    });
  }
  await page.locator(".team-list-close").click();
  await open();
  const headerTop = await page
    .locator(".team-list-header")
    .evaluate((node) => node.getBoundingClientRect().top);
  await page.locator(".team-list-rows").evaluate((node) => {
    node.scrollTop = node.scrollHeight;
  });
  assert.equal(
    await page
      .locator(".team-list-header")
      .evaluate((node) => node.getBoundingClientRect().top),
    headerTop,
  );
  const list = page.locator(".team-list-rows");
  const checkEquipment = async (anchor) => {
    assert.equal(await anchor.getAttribute("title"), null);
    const tip = anchor.getByRole("tooltip");
    await tip.waitFor();
    assert.ok(
      await tip.evaluate((node) => {
        const area = node.closest(".team-list-rows");
        const bounds = area.getBoundingClientRect();
        const rect = node.getBoundingClientRect();
        const gear = node.parentElement.getBoundingClientRect();
        return (
          (rect.bottom <= gear.top || rect.top >= gear.bottom) &&
          rect.left >= bounds.left &&
          rect.right <= bounds.left + area.clientWidth &&
          rect.top >= bounds.top &&
          rect.bottom <= bounds.top + area.clientHeight
        );
      }),
      "Equipment details stay inside the visible list",
    );
  };
  const dialog = page.locator("#team-list-dialog");
  const teamBox = await dialog.boundingBox();
  const scroll = await list.evaluate((node) => node.scrollTop);
  assert.ok(scroll > 0);
  await mode("Solo DPS");
  assert.deepEqual(await dialog.boundingBox(), teamBox);
  assert.deepEqual(
    await ids(),
    sortTeams(solos).map((e) => e.id),
  );
  assert.equal(await list.evaluate((node) => node.scrollTop), 0);
  assert.equal(await list.locator(".compact-character").count(), solos.length);
  assert.equal(
    await page.locator(".roster-controls button:disabled").count(),
    2,
  );
  const columns = () =>
    list.evaluate(
      (node) => getComputedStyle(node).gridTemplateColumns.split(" ").length,
    );
  assert.equal(await columns(), 2);
  await page.screenshot({ path: path.join(output, "solo-list-desktop.png") });
  const gear = list.locator(".compact-equipment");
  await gear.first().hover();
  await checkEquipment(gear.first());
  await gear.last().hover();
  await checkEquipment(gear.last());
  await page.getByRole("searchbox").fill("Zero");
  assert.deepEqual(
    (
      await list.locator(".compact-character > strong").allTextContents()
    ).sort(),
    ["Zero (Female)", "Zero (Male)"],
  );
  await gear.last().hover();
  await checkEquipment(gear.last());
  await page.getByRole("searchbox").fill("Mint");
  assert.deepEqual(await ids(), ["solo-mint"]);
  const mintRank = sortTeams(solos).findIndex((e) => e.id === "solo-mint") + 1;
  assert.equal(
    await rows.locator(".team-row-select").textContent(),
    `#${mintRank}`,
  );
  await mode("Teams");
  assert.equal(await list.evaluate((node) => node.scrollTop), scroll);
  assert.equal(await page.getByRole("searchbox").inputValue(), "");
  await list.evaluate((node) => {
    node.scrollTop = 0;
  });
  await page.screenshot({ path: path.join(output, "team-list-desktop.png") });
  await filter("include");
  await portrait("Mint").click();
  await portrait("Hotori").click();
  assert.deepEqual(await ids(), matching(["Mint", "Hotori"]));
  await page.screenshot({ path: path.join(output, "team-list-include.png") });
  await mode("Solo DPS");
  assert.equal(await page.locator("#roster-picker").count(), 0);
  assert.deepEqual(await ids(), ["solo-mint"]);
  await page.getByRole("searchbox").fill("");
  assert.equal(await rows.count(), solos.length);
  await mode("Teams");
  assert.deepEqual(await ids(), matching(["Mint", "Hotori"]));
  await filter("exclude");
  await portrait("Zero").focus();
  await page.keyboard.press("Space");
  assert.deepEqual(await ids(), matching(["Mint", "Hotori"], ["Zero"]));
  await page.keyboard.press("Escape");
  assert.equal(await page.locator("#roster-picker").count(), 0);
  assert.equal(await page.locator("#team-list-dialog[open]").count(), 1);
  await page.keyboard.press("Escape");
  assert.equal(
    await page
      .locator("#team-list-btn")
      .evaluate((node) => node === document.activeElement),
    true,
  );
  assert.equal(await page.locator("#script-input").inputValue(), original);
  await open();
  assert.deepEqual(await ids(), matching(["Mint", "Hotori"], ["Zero"]));
  assert.equal(
    await page.locator("[data-filter=include] .filter-count").textContent(),
    "2",
  );
  assert.equal(
    await page.locator("[data-filter=exclude] .filter-count").textContent(),
    "1",
  );
  await filter("exclude");
  await page.getByRole("button", { name: "Clear All", exact: true }).click();
  assert.deepEqual(await ids(), matching(["Mint", "Hotori"]));
  await portrait("Mint").click();
  assert.equal(await rows.count(), 0);
  assert.match(
    await page.locator(".team-list-empty").textContent(),
    /No teams/,
  );
  await filter("include");
  await page.getByRole("button", { name: "Clear All", exact: true }).click();
  assert.deepEqual(await ids(), matching([], ["Mint"]));
  await filter("exclude");
  await page.getByRole("button", { name: "Clear All", exact: true }).click();
  await page.getByRole("searchbox", { name: "Search characters" }).click();
  assert.equal(await page.locator("#roster-picker").count(), 0);
  await page.getByRole("searchbox").fill("mint HOT");
  assert.deepEqual(await ids(), matching(["Mint", "Hotori"]));
  // Escape on a search input first clears its native value in some browsers.
  await page.locator(".team-list-close").click();
  await open();
  assert.equal(await page.getByRole("searchbox").inputValue(), "mint HOT");
  await page.getByRole("searchbox").fill("");
  const equipment = page.locator(".compact-equipment").first();
  await equipment.focus();
  await checkEquipment(equipment);
  for (let i = 0; i < 12; i++) {
    await page.keyboard.press("Tab");
    assert.ok(
      await page.evaluate(() =>
        document
          .querySelector("#team-list-dialog")
          .contains(document.activeElement),
      ),
    );
  }
  await page.keyboard.press("Escape");
  for (const preset of presets.scripts.filter((script) => script.selectable)) {
    await open();
    if (preset.id.startsWith("solo-")) await mode("Solo DPS");
    await page
      .locator(`[data-team-id="${preset.id}"] .team-row-select`)
      .click();
    assert.equal(await page.locator("#team-list-dialog").count(), 0);
    assert.equal(
      await page.locator("#script-input").inputValue(),
      preset.source.replace(/\r\n?/g, "\n"), // Textareas normalize authored line endings.
    );
    assert.equal(
      await page.locator("#tab-config").getAttribute("aria-selected"),
      "true",
    );
  }
  assert.deepEqual(
    await audit(),
    before,
    "Browsing, filters and loading cannot create simulation work",
  );
  await page.setViewportSize({ width: 390, height: 844 });
  await open();
  assert.ok(
    await page.evaluate(
      () => document.documentElement.scrollWidth <= innerWidth,
    ),
  );
  await page.screenshot({ path: path.join(output, "team-list-390.png") });
  const mobileBox = await dialog.boundingBox();
  await mode("Solo DPS");
  assert.equal(await columns(), 1);
  assert.deepEqual(await dialog.boundingBox(), mobileBox);
  assert.ok(
    await list.evaluate((node) => node.scrollWidth <= node.clientWidth),
  );
  await page.screenshot({ path: path.join(output, "solo-list-390.png") });
  await page.setViewportSize({ width: 320, height: 844 });
  await gear.first().hover();
  await checkEquipment(gear.first());
  assert.ok(
    await list.locator(".team-row-dps strong").evaluateAll((scores) =>
      scores.every((score) => {
        const range = document.createRange();
        range.selectNodeContents(score);
        return (
          range.getClientRects().length === 1 &&
          score.scrollWidth <= score.clientWidth
        );
      }),
    ),
    "Solo DPS values fit on one line at 320px",
  );
  await page.setViewportSize({ width: 390, height: 844 });
  await mode("Teams");
  await filter("exclude");
  await portrait("Mint").click();
  const bounds = await page.locator("#roster-picker").boundingBox();
  assert.ok(
    bounds.x >= 0 &&
      bounds.x + bounds.width <= 390 &&
      bounds.y + bounds.height <= 844,
  );
  await page.screenshot({
    path: path.join(output, "team-list-picker-390.png"),
  });
  await page.getByRole("button", { name: "Clear All", exact: true }).click();
  await page.keyboard.press("Escape");
  await page.keyboard.press("Escape");
  await page.setViewportSize({ width: 1440, height: 1000 });
  await open();
  await page
    .locator(`[data-team-id="${presets.default}"] .team-row-select`)
    .click();
}

export async function pickerHeaderAcceptance(page, output) {
  for (const width of [1440, 390]) {
    await page.setViewportSize({ width, height: 1000 });
    for (const category of [
      "characters",
      "weapons",
      "cartridges",
      "targets",
      "actions",
      "stats",
    ]) {
      await page.locator(`[data-search=${category}]`).click();
      const dialog = page.getByRole("dialog", {
        name: category[0].toUpperCase() + category.slice(1),
        exact: true,
      });
      assert.equal(await dialog.locator("h2").count(), 0);
      const search = dialog.getByRole("searchbox", { name: "Search names" });
      const close = dialog.getByRole("button", { name: "Close name search" });
      const a = await search.boundingBox(),
        b = await close.boundingBox();
      assert.ok(Math.abs(a.y + a.height / 2 - b.y - b.height / 2) <= 1);
      assert.ok(b.x >= a.x + a.width && b.x + b.width <= width);
      await search.fill("NoSuchReferenceName");
      assert.match(await dialog.textContent(), /No matching names/);
      await search.fill("");
      if (width === 1440 && ["weapons", "cartridges"].includes(category)) {
        const editor = page.locator("#script-input");
        const draft = await editor.inputValue();
        const expected =
          category === "weapons"
            ? "fork_lingganzhongjiezhe"
            : "crimsontwinbutterflies";
        await page.evaluate(() => {
          Object.defineProperty(navigator, "clipboard", {
            configurable: true,
            value: {
              writeText: async (code) => (window.__copiedSnippet = code),
            },
          });
        });
        try {
          const card = dialog.getByRole("button", {
            name: new RegExp(expected),
          });
          await card.click();
          await dialog.getByText(`Copied ${expected} to clipboard.`).waitFor();
          assert.equal(
            await page.evaluate(() => window.__copiedSnippet),
            expected,
          );
          await page.evaluate(() => {
            navigator.clipboard.writeText = () =>
              Promise.reject(new Error("Clipboard denied"));
          });
          await card.press("Enter");
          const manual = dialog.getByRole("textbox", {
            name: "Script ID to copy",
          });
          assert.equal(await manual.inputValue(), expected);
          assert.ok(
            await manual.evaluate(
              (field) =>
                document.activeElement === field &&
                field.selectionStart === 0 &&
                field.selectionEnd === field.value.length,
            ),
          );
          assert.equal(await editor.inputValue(), draft);
        } finally {
          await page.evaluate(() => {
            delete navigator.clipboard;
            delete window.__copiedSnippet;
          });
        }
      }
      if (category === "characters") {
        await page.screenshot({
          path: path.join(output, `name-search-${width}.png`),
        });
      }
      await close.click();
      assert.equal(await page.locator("#search-dialog").count(), 0);
    }
  }
  await page.setViewportSize({ width: 1440, height: 1000 });
}

export async function teamListBusyAcceptance(page, exported) {
  await page.locator("#result-meta").waitFor({ state: "visible" });
  await page.locator("#team-list-btn").click();
  assert.equal(
    await page.locator(".team-row-select:disabled").count(),
    await page.locator(".team-list-row").count(),
  );
  assert.match(
    await page.locator(".team-list-meta").textContent(),
    /current execution/,
  );
  await page.keyboard.press("Escape");
  const beforeLink = await page.locator("#script-input").inputValue();
  await page.evaluate(() => {
    location.hash = "t/nanally-blossom";
  });
  await page
    .getByText(/Finish or stop the current execution, then open the share link/)
    .waitFor();
  assert.equal(await page.locator("#script-input").inputValue(), beforeLink);
  assert.equal(await page.locator("#stop-btn").count(), 1);
  await page.locator("#stop-btn").click();
  await page.waitForFunction(() =>
    document
      .querySelector("#run-status")
      ?.textContent.startsWith("Simulation stopped"),
  );
  const previous = await exported(page);
  await page.evaluate(() => {
    location.hash = "t/mint-blossom";
  });
  await page
    .getByRole("button", { name: "Save as local draft", exact: true })
    .waitFor();
  await page.locator("#tab-results").click();
  assert.equal((await exported(page)).source, previous.source);
  await page.locator("#team-list-btn").click();
  await page
    .locator('[data-team-id="nanally-blossom"] .team-row-select')
    .click();
  await page.locator("#tab-results").click();
  const retained = await exported(page);
  assert.equal(retained.source, previous.source);
  assert.deepEqual(retained.aggregate, previous.aggregate);
  assert.deepEqual(retained.samples, previous.samples);
}
