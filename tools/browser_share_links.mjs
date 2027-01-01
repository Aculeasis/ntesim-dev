import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { assertSelectSize, instrument } from "./browser_support.mjs";

const configKey = "ntesim_config_v3";

async function waitForCopyToast(page) {
  const toast = page.locator('.share-link-notice[data-tone="success"]');
  await toast
    .getByRole("status")
    .getByText("Link copied", { exact: true })
    .waitFor();
  const { x, y, width } = await toast.boundingBox();
  assert.ok(Math.abs(x + width / 2 - page.viewportSize().width / 2) <= 1);
  assert.ok(y >= 0 && y <= 24);
  assert.equal(
    await toast.evaluate((node) => getComputedStyle(node).position),
    "fixed",
  );
}

async function checkLanguageReference(page) {
  const url = page.url();
  const draft = await page.locator("#script-input").inputValue();
  await page.evaluate(() => window.scrollTo({ top: 32, behavior: "instant" }));
  const scrollY = () => page.evaluate(() => window.scrollY);
  const initialY = await scrollY();
  assert.ok(initialY > 0);
  await page.locator("#language-help").click();
  const dialog = page.locator("#language-dialog");
  await page.mouse.move(2, 2);
  await page.mouse.wheel(0, -180);
  await dialog.locator("article").hover();
  await page.mouse.wheel(0, 180);
  await page.waitForFunction(
    () => document.querySelector("#language-dialog article").scrollTop > 0,
  );
  assert.equal(await scrollY(), initialY, "Only the modal content scrolls");
  await dialog
    .getByRole("button", { name: "Action parameters" })
    .first()
    .click();
  await page.waitForFunction(
    () => document.activeElement.id === "dsl-action-parameters",
  );
  const search = dialog.getByRole("searchbox");
  await search.fill("start_hp%");
  await dialog
    .getByRole("status")
    .filter({ hasText: /^1 \/ / })
    .waitFor();
  await search.press("Enter");
  await dialog
    .getByRole("status")
    .filter({ hasText: /^2 \/ / })
    .waitFor();
  await search.fill("");
  await dialog.getByRole("navigation").getByText("Examples").click();
  await page.waitForFunction(
    () => document.activeElement.id === "dsl-examples",
  );
  assert.equal(page.url(), url);
  assert.equal(await page.locator("#script-input").inputValue(), draft);
  await dialog.getByRole("button", { name: "Close reference" }).click();
  assert.equal(await scrollY(), initialY);
  await page.mouse.move(2, 2);
  await page.mouse.wheel(0, -180);
  await page.waitForFunction(() => window.scrollY === 0);
}

async function checkScriptFormatting(page) {
  const input = page.locator("#script-input");
  const format = page.getByRole("button", { name: "Format", exact: true });
  const source =
    '#@name="Akane"\nakane char lvl=80/80;target lvl=80;active akane;while 1{if .akane.skill.ready{akane   skill;}akane attack;} // end';
  const selection = () =>
    input.evaluate((area) => [
      area.value.slice(area.selectionStart, area.selectionEnd),
      area.selectionDirection,
    ]);
  await input.fill(source);
  await input.evaluate((area) => {
    const start = area.value.indexOf("akane   skill");
    area.setSelectionRange(start, start + "akane   skill".length, "backward");
  });
  await format.click();
  const formatted = await input.inputValue();
  assert.ok(formatted.startsWith('#@name="Akane"\n'));
  assert.ok(
    formatted.endsWith(
      "while 1 {\n  if .akane.skill.ready { akane skill; }\n  akane attack;\n}  // end\n",
    ),
  );
  assert.deepEqual(await selection(), ["akane skill", "backward"]);
  await input.press("Shift+Alt+f");
  await input.press("Control+z");
  assert.equal(await input.inputValue(), source);
  assert.deepEqual(await selection(), ["akane   skill", "backward"]);
  await input.press("Control+y");
  assert.equal(await input.inputValue(), formatted);
  await input.press("Control+z");
  await page.evaluate(() => {
    document.execCommand = undefined;
  });
  await input.press("Shift+Alt+f");
  assert.equal(await input.inputValue(), formatted);
  await input.press("Control+z");
  assert.equal(await input.inputValue(), source);
  await input.press("Control+Shift+z");
  assert.equal(await input.inputValue(), formatted);
  await page.evaluate(() => {
    delete document.execCommand;
  });
  const unfinished = 'linko skill[sync="';
  await input.fill(unfinished);
  await format.click();
  await page.getByText("Cannot format this script.", { exact: true }).waitFor();
  assert.equal(await input.inputValue(), unfinished);
  await page.getByRole("button", { name: "Save as local draft" }).waitFor();
}

async function checkScriptNames(page) {
  const title = page.locator("#view-title");
  const field = page.getByLabel("Script name", { exact: true });
  const input = page.locator("#script-input");
  const original = await title.textContent();
  await title.locator("svg").click();
  await field.fill("Long title ".repeat(12));
  assert.ok(
    await page.evaluate(
      () => document.documentElement.scrollWidth <= innerWidth,
    ),
  );
  await field.press("Escape");
  assert.equal(await title.textContent(), original);
  await title.click();
  await page.getByRole("button", { name: "Cancel rename" }).click();
  assert.equal(await title.textContent(), original);
  const preset = await input.inputValue();
  assert.ok(preset.startsWith(`#@name=${JSON.stringify(original)}\n`));
  await input.fill(preset.slice(preset.indexOf("\n") + 1));
  await title.click();
  await field.fill("Local variant");
  await field.press("Enter");
  assert.ok(!(await input.inputValue()).includes("#@name"));
  await input.fill((await input.inputValue()) + "\n# edit");
  assert.equal(await title.textContent(), "Local variant");

  const script =
    "options stop=victory iteration=1; mint char lvl=80/80 awakening=0 talent=1; target hp=100000000 def=0 resist%=0; active mint; mint attack; wait(1);";
  await page.evaluate((s) => navigator.clipboard.writeText(s), script);
  await input.selectText();
  await input.press("Control+v");
  await page.locator("#run-btn:enabled").waitFor();
  assert.equal(await title.textContent(), "Mint");
  await input.fill('#@name="<svg onload=alert(1)>\\u202e"\n' + script);
  assert.equal(await title.textContent(), "svg onload=alert(1)");
  assert.equal(await title.locator("svg").count(), 1);
  await page.locator("#run-btn").click();
  await page.locator('#tab-results[aria-selected="true"]').waitFor();
  await page.locator("#tab-config").click();
  await title.click();
  await field.fill('Тест "A"');
  await page.getByRole("button", { name: "Save name" }).click();
  assert.equal(await input.inputValue(), '#@name="Тест \\"A\\""\n' + script);
  const stale = page.getByText("Draft changed · Run to update results.");
  assert.equal(await stale.count(), 0);
  await input.fill((await input.inputValue()) + " wait(1);");
  await stale.waitFor();
  await page.locator("#run-status").filter({ hasText: "Last run" }).waitFor();
  assert.equal(await page.locator("#run-progress").count(), 0);
  await page.reload();
  await page.locator("#run-btn:enabled").waitFor();
  assert.equal(await title.textContent(), 'Тест "A"');
  await page.locator("#scripts-btn").click();
  await page.locator(".script-more").first().click();
  await page
    .getByRole("button", { name: "Rename", exact: true })
    .first()
    .click();
  await field.fill("Library edit");
  await field.press("Enter");
  await page.keyboard.press("Escape");
  assert.ok((await input.inputValue()).startsWith('#@name="Library edit"\n'));
}

export async function shareLinksAcceptance(browser, base, root) {
  const sender = await browser.newContext({
    viewport: { width: 390, height: 844 },
  });
  const recipient = await browser.newContext();
  try {
    await sender.grantPermissions(["clipboard-read", "clipboard-write"], {
      origin: new URL(base).origin,
    });
    const from = await sender.newPage();
    await from.goto(base);
    await from.locator("#language-help").click();
    const reference = from.locator("#language-dialog");
    await reference.getByLabel("Go to section").selectOption("quick-start");
    const sample = reference.locator(".dsl-sample").first();
    await sample.getByRole("button", { name: "Copy" }).click();
    await sample.getByText("Copied").waitFor();
    assert.equal(
      await from.evaluate(() => navigator.clipboard.readText()),
      (await sample.locator("code").textContent()).trimEnd(),
    );
    await reference.getByRole("button", { name: "Close reference" }).click();
    await from.locator("#team-list-btn").click();
    const row = from.locator('[data-team-id="mint-blossom"]');
    const copy = row.locator(".team-row-copy");
    await copy.scrollIntoViewIfNeeded();
    const [card, button] = await Promise.all([
      row.boundingBox(),
      copy.boundingBox(),
    ]);
    assert.ok(button.x + button.width <= 390);
    assert.ok(
      Math.abs(card.x + card.width - button.x - button.width - 11) <= 1,
    );
    assert.ok(
      Math.abs(card.y + card.height - button.y - button.height - 11) <= 1,
    );
    await copy.click();
    await waitForCopyToast(from);
    const teamLink = await from.evaluate(() => navigator.clipboard.readText());
    assert.equal(teamLink, `${base}#t/mint-blossom`);
    await from.locator(".team-list-close").click();
    await checkScriptNames(from);
    const copyScript = from.getByRole("menuitem", { name: "Copy script link" });
    const mode = (name) => from.getByRole("menuitemradio", { name });
    const draft = await from.locator("#script-input").inputValue();
    await from.locator("#tools-btn").press("Enter");
    assert.equal(await mode("Short").isChecked(), true);
    const linkRow = await from.locator(".script-link-row").boundingBox();
    assert.ok(linkRow.x >= 0 && linkRow.x + linkRow.width <= 390);
    await copyScript.click();
    await waitForCopyToast(from);
    const shortLink = await from.evaluate(() => navigator.clipboard.readText());
    assert.match(shortLink.slice(base.length), /^#c\/[A-Za-z0-9_-]+$/);
    assert.equal(await from.locator("#script-input").inputValue(), draft);

    await from.setViewportSize({ width: 1440, height: 1000 });

    const shared = '#@name="Shared Ψ 漢字 😀"\nset_blalala(1);\n';
    const expectedDiagnostic = /Unknown built-in 'set_blalala'/;
    const scriptInput = from.locator("#script-input");
    await scriptInput.fill(shared);
    await from.locator("#diagnostics").getByText(expectedDiagnostic).waitFor();
    const saveScript = async () => {
      await from.locator("#tools-btn").click();
      const downloading = from.waitForEvent("download");
      await from.getByRole("menuitem", { name: "Save script" }).click();
      return downloading;
    };
    const download = await saveScript();
    const buffer = fs.readFileSync(await download.path());
    assert.equal(buffer.toString("utf8"), shared);
    await scriptInput.fill(shared + "# replace before import\n");
    await from.locator("#tools-btn").click();
    const windowsScript = shared.replaceAll("\n", "\r\n");
    await from.locator("#import-input").setInputFiles({
      name: download.suggestedFilename(),
      mimeType: "text/plain",
      buffer: Buffer.from(windowsScript),
    });
    await from.locator("#tools-dialog").waitFor({ state: "hidden" });
    assert.equal(await scriptInput.inputValue(), shared);
    assert.equal(
      await from.locator("#view-title").textContent(),
      "Shared Ψ 漢字 😀 (2)",
    );
    await scriptInput.press("Control+End");
    await from.keyboard.insertText("# note");
    await scriptInput.press("Control+z");
    await scriptInput.press("Control+a");
    await scriptInput.press("Backspace");
    await scriptInput.press("Control+z");
    const restored = await saveScript();
    assert.equal(fs.readFileSync(await restored.path(), "utf8"), windowsScript);
    await from.reload();
    await from.locator("#diagnostics").getByText(expectedDiagnostic).waitFor();
    assert.equal(await scriptInput.inputValue(), shared);
    await from.locator("#tools-btn").click();
    await mode("Full").click();
    await from.keyboard.press("Escape");
    await from.locator("#tools-btn").click();
    assert.equal(await mode("Full").isChecked(), true);
    await copyScript.click();
    await waitForCopyToast(from);
    const scriptLink = await from.evaluate(() =>
      navigator.clipboard.readText(),
    );
    assert.match(scriptLink.slice(base.length), /^#s\/[A-Za-z0-9_-]+$/);
    assert.equal(scriptLink.split("#")[0], base);

    const localDraft = "# recipient's local draft\n";
    await instrument(recipient);
    await recipient.addInitScript(
      ({ key, source }) => {
        if (location.origin !== "null" && localStorage.getItem(key) === null) {
          localStorage.setItem(
            key,
            JSON.stringify({ source, preset: "mint-blossom" }),
          );
        }
      },
      { key: configKey, source: localDraft },
    );
    const to = await recipient.newPage();
    const waitForSource = (source) =>
      to.waitForFunction(
        (value) => document.querySelector("#script-input")?.value === value,
        source,
      );
    const savedSource = () =>
      to.evaluate(
        (key) => JSON.parse(localStorage.getItem(key)).source,
        configKey,
      );
    const editable = to.getByRole("button", {
      name: "Save as local draft",
      exact: true,
    });
    const diagnostic = to.locator("#diagnostics").getByText(expectedDiagnostic);
    await to.goto(shortLink);
    await editable.waitFor();
    await to.locator("#run-btn:enabled").waitFor();
    const formatted = await to.locator("#script-input").inputValue();
    assert.equal(
      formatted.trim().replace(/\s+/g, " "),
      draft.slice(draft.indexOf("\n") + 1),
    );
    assert.equal(await savedSource(), localDraft);
    assert.equal(
      await to.evaluate(() => window.__browserAudit.executionRequests),
      0,
    );
    await to.goto(shortLink.replace("#c/", "#b/"));
    await to
      .getByRole("alert")
      .getByText(/failed its checksum/)
      .waitFor();
    assert.equal(await to.locator("#script-input").inputValue(), formatted);
    assert.equal(await savedSource(), localDraft);
    await to.goto(scriptLink);
    await waitForSource(shared);
    await diagnostic.waitFor();
    assert.equal(
      await to.locator("#view-title").textContent(),
      "Shared Ψ 漢字 😀",
    );
    await to.locator(".script-title").click();
    await to.getByLabel("Script name", { exact: true }).fill("Temporary title");
    await to.getByRole("button", { name: "Save name" }).click();
    assert.equal(
      await to.locator("#view-title").textContent(),
      "Temporary title",
    );
    assert.equal(await to.locator("#run-btn").isDisabled(), true);
    assert.equal(await savedSource(), localDraft);
    await to.reload();
    await waitForSource(shared);
    assert.equal(await savedSource(), localDraft);
    assert.equal(
      await to.evaluate(() => window.__browserAudit.executionRequests),
      0,
    );
    await to.goto(base);
    await waitForSource(localDraft);

    const team = fs
      .readFileSync(path.join(root, "presets/studio/mint-blossom.nte"), "utf8")
      .replace(/\r\n?/g, "\n");
    await to.goto(teamLink);
    await waitForSource(team);
    await checkScriptFormatting(to);
    assert.equal(await savedSource(), localDraft);
    const changedTeam = team + "\n# unfinished rotation\n";
    await to.locator("#script-input").fill(changedTeam);
    const decline = to.waitForEvent("dialog").then(async (dialog) => {
      await dialog.dismiss();
      assert.equal(dialog.type(), "confirm");
    });
    await to.evaluate(() => history.back());
    await decline;
    await to.waitForURL(teamLink);
    assert.equal(await to.locator("#script-input").inputValue(), changedTeam);
    assert.equal(await savedSource(), localDraft);
    to.once("dialog", (dialog) => dialog.accept());
    await to.evaluate(() => history.back());
    await waitForSource(localDraft);
    await to.evaluate(() => history.forward());
    await waitForSource(team);
    await to.reload();
    await waitForSource(team);
    await to.waitForFunction(
      () => document.querySelector("#run-btn")?.disabled === false,
    );
    assert.equal(await savedSource(), localDraft);
    assert.equal(
      await to.evaluate(() => window.__browserAudit.executionRequests),
      0,
    );

    await checkLanguageReference(to);
    assert.equal(await savedSource(), localDraft);

    await to.evaluate(() => {
      const prototype = Worker.prototype;
      const post = prototype.postMessage;
      prototype.postMessage = function (message, ...args) {
        if (message.format !== "script" || message.operation !== "decode") {
          return post.call(this, message, ...args);
        }
        prototype.postMessage = post;
        window.__resumeShareDecode = () => post.call(this, message, ...args);
      };
    });
    await to.goto(scriptLink);
    await to.waitForFunction(() => Boolean(window.__resumeShareDecode));
    const newer = "# recipient edit while opening the link\n";
    await to.locator("#script-input").fill(newer);
    const before = await to.evaluate(() => window.__browserAudit.messages);
    await to.evaluate(() => window.__resumeShareDecode());
    await to.waitForFunction(
      (count) => window.__browserAudit.messages > count,
      before,
    );
    assert.equal(await to.locator("#script-input").inputValue(), newer);
    assert.equal(await savedSource(), localDraft);

    await to.goto(`${base}#s/broken%`);
    await to
      .locator('.share-link-notice[data-tone="error"] [role="alert"]')
      .getByText(/invalid Base64URL/)
      .waitFor();
    assert.equal(await to.locator("#script-input").inputValue(), newer);
    await to.goto(`${base}#t/unknown-team`);
    await to
      .locator('.share-link-notice[data-tone="error"] [role="alert"]')
      .getByText(/does not match/)
      .waitFor();
    assert.equal(await to.locator("#script-input").inputValue(), newer);
    to.once("dialog", (dialog) => dialog.accept());
    await to.goto(scriptLink);
    await waitForSource(shared);
    await to.locator("#script-input").fill(shared + "# accepted edit\n");
    await editable.click();
    await to.waitForFunction(() => !location.hash);
    await to.reload();
    await waitForSource(shared + "# accepted edit\n");
    assert.equal(await editable.count(), 0);
    await to.locator("#scripts-btn").click();
    await to.locator(".script-open").last().click();
    await waitForSource(localDraft);
    await to.locator("#scripts-btn").click();
    await to.getByText("Duplicate current").click();
    await to.locator("#script-input").fill("# experimental draft");
    await to.locator("#team-list-btn").click();
    await to.locator(".team-row-select").first().click();
    await to.reload();
    await to.locator("#scripts-btn").click();
    await to.locator(".script-open").filter({ hasText: "copy" }).click();
    await waitForSource("# experimental draft");
    await checkTeamPreviews(to);
    await checkDraftWorkflow(to, root);
    await checkGearDraft(to, root);
    await checkModifierShortLink(browser, from, base);
  } finally {
    await recipient.close();
    await sender.close();
  }
}

async function checkModifierShortLink(browser, sender, base) {
  const source = `options stop=victory iteration=1 crit=fixed;
mint char lvl=80/80 awakening=0 talent=1;
mint add stats hp=100 burst_dmg%=0.30 summon_dmg%=0.15
  resist_pen%=0.25 chaos_pen%=0.40 mental_pen%=0;
target hp=10000000 def=0 resist%=0.20;
active mint; mint attack;
`;
  await sender.keyboard.press("Escape");
  await sender.locator("#tab-config").click();
  await sender.locator("#script-input").fill(source);
  await sender.locator("#run-btn:enabled").waitFor();
  await sender.locator("#tools-btn").click();
  await sender
    .getByRole("menuitemradio", { name: "Short", exact: true })
    .click();
  await sender.keyboard.press("Escape");
  await sender.locator("#tools-btn").click();
  await sender.getByRole("menuitem", { name: "Copy script link" }).click();
  await waitForCopyToast(sender);
  const link = await sender.evaluate(() => navigator.clipboard.readText());
  assert.ok(link.startsWith(base));
  assert.match(new URL(link).hash, /^#[bcz]\/[A-Za-z0-9_-]+$/);

  const context = await browser.newContext();
  try {
    const page = await context.newPage();
    await page.goto(link);
    await page.waitForFunction(() =>
      document.querySelector("#script-input")?.value.includes("mental_pen%=0"),
    );
    const restored = await page.locator("#script-input").inputValue();
    await page.reload();
    await page.waitForFunction(
      (text) => document.querySelector("#script-input")?.value === text,
      restored,
    );
    await page.locator("#run-btn:enabled").waitFor();
    await page
      .getByRole("button", { name: "Edit Mint weapon", exact: true })
      .click();
    const dialog = page.locator("#build-dialog");
    assert.equal(await dialog.locator("[name=hp]").inputValue(), "100");
    await dialog
      .locator(".added-stats-tabs")
      .getByRole("button", { name: "modifiers", exact: true })
      .click();
    for (const [field, expected] of [
      ["burst_damage_bonus", "30"],
      ["summon_damage_bonus", "15"],
      ["resistance_penetration", "25"],
      ["chaos_penetration", "40"],
      ["mental_penetration", "0"],
      ["cosmos_penetration", ""],
    ]) {
      assert.equal(
        await dialog.locator(`[name="${field}"]`).inputValue(),
        expected,
        field,
      );
    }
  } finally {
    await context.close();
  }
}

async function checkTeamPreviews(page) {
  const list = async () => {
    await page.locator("#scripts-btn").click();
    const names = await page.locator(".script-open").allTextContents();
    await page.keyboard.press("Escape");
    return names;
  };
  const browse = async (id) => {
    await page.locator("#team-list-btn").click();
    await page.locator('[data-team-id="' + id + '"] .team-row-select').click();
  };
  const saved = await list();
  await browse("mint-blossom");
  await browse("nanally-blossom");
  await page.reload();
  await page.locator("#run-btn:enabled").waitFor();
  assert.deepEqual(await list(), saved);
  await page.locator("#scripts-btn").click();
  await page.getByText("Save current", { exact: true }).click();
  await page.reload();
  await page.locator("#run-btn:enabled").waitFor();
  assert.equal((await list()).length, saved.length + 1);
  await browse("mint-blossom");
  const input = page.locator("#script-input");
  await input.fill((await input.inputValue()) + "\n# my variant");
  await browse("nanally-blossom");
  const scripts = await list();
  assert.equal(scripts.length, saved.length + 2);
  await page.locator("#scripts-btn").click();
  await page.locator(".script-more").first().click();
  const remove = page.locator(".script-row").first().getByText("Delete");
  const confirm = page.getByRole("dialog", { name: `Delete “${scripts[0]}”?` });
  await remove.click();
  assert.equal(await confirm.locator("button:focus").textContent(), "Cancel");
  await page.keyboard.press("Escape");
  assert.ok(
    await remove.evaluate((button) => button === document.activeElement),
  );
  assert.deepEqual(
    await page.locator(".script-open").allTextContents(),
    scripts,
  );
  await remove.click();
  await confirm.getByRole("button", { name: "Delete" }).click();
  assert.deepEqual(
    await page.locator(".script-open").allTextContents(),
    scripts.slice(1),
  );
  await page.reload();
  assert.deepEqual(await list(), scripts.slice(1));

  await page.locator("#scripts-btn").click();
  await page.locator(".script-more").first().click();
  await page.locator(".script-options").getByText("Duplicate").click();
  await page.locator("#scripts-btn").click();
  const current = page.locator('.script-open[aria-current="true"]');
  assert.equal(await current.textContent(), scripts[1] + " copy");
  const clear = page.locator(".scripts-footer button");
  const confirmAll = page.getByRole("dialog", {
    name: `Delete all saved scripts (${scripts.length})?`,
  });
  await clear.click();
  assert.equal(
    await confirmAll.locator("button:focus").textContent(),
    "Cancel",
  );
  await page.keyboard.press("Escape");
  assert.equal(await page.locator(".script-open").count(), scripts.length);
  assert.ok(await clear.evaluate((node) => node === document.activeElement));

  const config = () =>
    page.evaluate((key) => JSON.parse(localStorage.getItem(key)), configKey);
  const before = await config();
  await clear.click();
  await confirmAll.getByRole("button", { name: "Delete all" }).click();
  await page.getByText(/No saved scripts yet/).waitFor();
  assert.equal(await clear.count(), 0);
  await page.reload();
  assert.deepEqual(await list(), []);
  const after = await config();
  assert.equal(after.preview, true);
  assert.deepEqual(after.editor, before.editor);
  assert.equal(after.phoneWrap, before.phoneWrap);
  assert.equal(after.preset, before.preset);

  await page.locator("#scripts-btn").click();
  await page.getByText("Save current", { exact: true }).click();
  await page.evaluate(() => {
    location.hash = "t/mint-blossom";
  });
  await page.getByRole("button", { name: "Save as local draft" }).waitFor();
  const temporary = (await input.inputValue()) + "\n# temporary edit";
  await input.fill(temporary);
  await page.locator("#scripts-btn").click();
  await clear.click();
  await page.locator("#delete-script-dialog .delete-script-confirm").click();
  assert.equal(await input.inputValue(), temporary);
  assert.deepEqual((await config()).others, []);
  await page.keyboard.press("Escape");
  await page.getByRole("button", { name: "Save as local draft" }).click();
  await page.waitForFunction(() => !location.hash);
}

async function checkBuildControls(page) {
  const weapon = page.locator(".gear-select").first();
  await weapon.click();
  const menu = page.locator(".gear-options");
  const input = page.locator("#script-input");
  const original = await input.inputValue();
  const changed = original.replace("fork_tigertally", "fork_prokaryon");
  await menu.locator('[data-id=""]').waitFor();
  const replacement = menu.locator('[data-id="weapon:fork_prokaryon"]');
  await replacement.click();
  await page.locator("#build-dialog .run-button").click();
  assert.equal(await input.inputValue(), changed);
  await page
    .locator("#diagnostics")
    .getByText(/Unsupported arc model for nanally/)
    .waitFor();
  assert.ok(await page.locator("#run-btn").isDisabled());
  await page.locator(".weapon-edit").first().click();
  await weapon.click();
  assert.equal(await replacement.getAttribute("aria-pressed"), "true");
  await page.keyboard.press("Escape");
  await page.keyboard.press("Escape");
  await input.fill(changed.replaceAll("nanally arc;", "nanally attack;"));
  await page.locator("#run-btn:enabled").waitFor();
  await input.fill(original);
  await page.locator(".weapon-edit").first().click();
  await page.locator("#build-level").press("ArrowDown");
  assert.equal(await page.locator("#build-level").inputValue(), "70");
  await page.locator('[aria-label="Weapon level minus 10"]').click();
  assert.equal(await page.locator("#build-weaponLevel").inputValue(), "70");
  for (const [level, cap] of [
    ["level", "cap"],
    ["weaponLevel", "weaponCap"],
  ]) {
    const current = page.locator("#build-" + level);
    const limit = page.locator("#build-" + cap);
    await limit.press("ArrowDown");
    await limit.press("ArrowDown");
    assert.equal(await current.inputValue(), "60");
    await current.fill("80");
    assert.equal(await current.inputValue(), "60");
    await limit.fill("80");
    assert.equal(await current.inputValue(), "60");
    await current.fill("80");
  }
  const dialog = page.locator("#build-dialog");
  const stats = dialog
    .locator(".build-tabs")
    .getByRole("button", { name: "Stats", exact: true });
  const alert = dialog.getByRole("alert");
  const cap = dialog.locator("#build-cap");
  const qte = dialog.locator("#build-qte");
  await assertSelectSize(dialog.locator("[name=count]"), qte);
  await qte.fill("4");
  await cap.fill("50");
  await stats.click();
  assert.match(await alert.textContent(), /Normal level 8 at 50\/50/);
  await dialog
    .getByRole("button", { name: "Level cap plus 10", exact: true })
    .click();
  assert.equal(await alert.count(), 0);
  await cap.press("ArrowDown");
  await dialog.locator(".run-button").click();
  assert.match(await alert.textContent(), /Normal level 8 at 50\/50/);
  assert.equal(await input.inputValue(), original);
  await cap.press("ArrowUp");
  assert.equal(await alert.count(), 0);
  for (let i = 0; i < 2; i++) await cap.press("ArrowUp");
  for (let i = 0; i < 3; i++)
    await dialog.locator("#build-level").press("ArrowUp");
  await qte.fill("8");
  const bonus = dialog.locator("[name=crit_damage_bonus]");
  assert.equal(await bonus.inputValue(), "120");
  await bonus.fill("126");
  await dialog.locator("[name=damage_bonus]").fill("");
  await dialog.locator("[name=chaos_bonus]").fill("12,5");
  const buildBounds = await dialog.boundingBox();
  const tabTop = (await stats.boundingBox()).y;
  await stats.click();
  assert.equal(await alert.count(), 0);
  assert.deepEqual(await dialog.boundingBox(), buildBounds);
  assert.equal((await stats.boundingBox()).y, tabTop);
  const stat = (name) =>
    dialog.locator(".stat-row").filter({ hasText: name }).locator("td").last();
  assert.match(await stat("CRIT DMG").textContent(), /↑ 176% \(\+2\.22%\)/);
  assert.match(
    await stat("Universal DMG Bonus").textContent(),
    /↓ 0% \(−9\.09%\)/,
  );
  assert.equal(await stat("Chaos DMG Bonus").textContent(), "↑ 12.5%");
  assert.equal(await input.inputValue(), original);
  await dialog.getByRole("button", { name: "Edit build" }).click();
  assert.equal((await stats.boundingBox()).y, tabTop);
  assert.equal(await bonus.inputValue(), "126");
  for (const name of [
    "normal",
    "skill",
    "ultimate",
    "qte",
    "refine",
    "cap",
    "weaponCap",
  ]) {
    const field = page.locator("#build-" + name);
    await field.fill("100");
    assert.equal(
      await field.inputValue(),
      name === "refine"
        ? "5"
        : name.toLowerCase().includes("cap")
          ? "80"
          : "10",
    );
  }
  assert.deepEqual(
    await page.locator("[name=count] option").allTextContents(),
    ["2", "4"],
  );
  await page.locator(".gear-select").last().click();
  await menu.locator('[data-id="set:Suit5"] img').waitFor();
  await page.keyboard.press("Escape");
  await page.keyboard.press("Escape");
  await page.locator(".weapon-edit").nth(1).click();
  await weapon.click();
  assert.deepEqual(
    await menu
      .locator("[data-rank]")
      .evaluateAll((nodes) => nodes.map((el) => el.dataset.rank)),
    ["S", "A", "B"],
  );
  assert.equal(
    await menu.locator('[data-id="weapon:fork_tigertally"]').count(),
    0,
  );
  await menu.locator('[data-rank="B"] button img').first().click();
}

async function checkGearDraft(page, root) {
  await page.locator("#tab-config").click();
  const script = fs
    .readFileSync(path.join(root, "presets/studio/chiz-charge.nte"), "utf8")
    .replace(/\r\n?/g, "\n");
  const input = page.locator("#script-input");
  await input.fill(script);
  await page.getByRole("button", { name: "Edit Chiz weapon" }).click();
  const dialog = page.locator("#build-dialog");
  await dialog.locator("[name=fons]").fill("250000");
  await dialog.locator("[name=refine]").fill("2");
  await dialog.locator("#build-weaponCap").press("ArrowDown");
  await dialog.locator("[name=count]").selectOption("2");
  const menu = page.locator(".gear-options");
  const pickers = dialog.locator(".gear-select");
  const restore = [];
  for (const picker of [pickers.first(), pickers.last()]) {
    await picker.click();
    restore.push(
      await menu.locator("[aria-pressed=true]").getAttribute("data-id"),
    );
    await menu.locator('[data-id=""]').click();
  }
  await dialog
    .locator(".build-tabs")
    .getByRole("button", { name: "Stats", exact: true })
    .click();
  await dialog.getByRole("button", { name: "Edit build" }).click();
  assert.equal(await input.inputValue(), script);
  for (const [i, id] of restore.entries()) {
    await pickers.nth(i).click();
    await menu.locator(`[data-id="${id}"]`).click();
  }
  await dialog.locator(".run-button").click();
  const updated = await input.inputValue();
  assert.match(
    updated,
    /chiz add weapon=fork_mamen refine=2 fons=250000 lvl=70\/70;/,
  );
  assert.match(updated, /chiz add cartridge=lostradiance count=2;/);
}

async function checkDraftWorkflow(page, root) {
  const script = fs
    .readFileSync(path.join(root, "presets/studio/nanally-blossom.nte"), "utf8")
    .replace(/\r\n?/g, "\n")
    .replace("iteration=1000", "iteration=3");
  const input = page.locator("#script-input");
  await input.fill(script);
  const weapon = page.locator("#team-cards .weapon-edit").first();
  await weapon.press("Enter");
  assert.equal(await page.locator('#build-dialog [name="gender"]').count(), 0);
  await checkBuildControls(page);
  await page.keyboard.press("Escape");
  assert.equal(await input.inputValue(), script);
  const zero = page.locator(
    '#team-cards [data-character-id="character:1046"] .weapon-edit',
  );
  const gender = page.getByRole("combobox", { name: "Gender" });
  const apply = page.locator("#build-dialog .run-button");
  await zero.click();
  assert.equal(await gender.inputValue(), "male");
  await assertSelectSize(gender, page.locator("#build-normal"));
  await apply.click();
  assert.equal(await input.inputValue(), script);
  await zero.click();
  await gender.selectOption("female");
  await apply.click();
  assert.match(await input.inputValue(), /zero char [^;]*gender=female/);
  await zero.click();
  assert.equal(await gender.inputValue(), "female");
  await page.locator("#build-qte").fill("7");
  await apply.click();
  assert.match(
    await input.inputValue(),
    /zero char [^;]*talent=8,8,8,7 gender=female/,
  );
  await input.fill(script);
  await weapon.click();
  await page.locator("#build-dialog [name=refine]").fill("2");
  await page.locator("#build-dialog .run-button").click();
  const updated = script.replace("refine=1", "refine=2");
  assert.equal(await input.inputValue(), updated);
  // Keep the edited line in place as the diagnostic and the stale team notice toggle.
  await input.evaluate((area) => {
    area.focus({ preventScroll: true });
    const end = area.value.indexOf(";");
    area.setSelectionRange(end, end);
    area.scrollIntoView({ block: "start", behavior: "instant" });
    window.scrollBy({ top: -150, behavior: "instant" });
  });
  await page.locator('.editor-actions[data-floating="true"]').waitFor();
  const top = async () => (await input.boundingBox()).y;
  const initialTop = await top();
  await input.press("Delete");
  await page.locator("#diagnostics").waitFor();
  assert.ok(Math.abs((await top()) - initialTop) <= 1);
  await input.press(";");
  await page.locator("#diagnostics").waitFor({ state: "hidden" });
  assert.ok(Math.abs((await top()) - initialTop) <= 1);
  await input.fill(updated.replace("fork_tigertally", "fork_typo"));
  await page.locator('#team-cards[data-stale="true"]').waitFor();
  assert.equal(await weapon.count(), 0);
  assert.equal(
    await page.locator(".source-error").first().textContent(),
    "fork_typo",
  );
  await page.locator(".run-issue").click();
  assert.equal(
    await input.evaluate((e) =>
      e.value.slice(e.selectionStart, e.selectionEnd),
    ),
    "fork_typo",
  );
  await input.fill(updated);
  await page.setViewportSize({ width: 390, height: 844 });
  await page.locator('#wrap-btn[aria-pressed="true"]').waitFor();
  await page.locator(".script-fold summary").click();
  assert.equal(await input.isVisible(), false);
  await page.setViewportSize({ width: 1440, height: 900 });
  await input.waitFor();
  await page.evaluate(() =>
    window.scrollTo({ top: document.body.scrollHeight, behavior: "instant" }),
  );
  await page.locator('.editor-actions[data-floating="true"] #run-btn').click();
  await page.locator("#rollup-cards").waitFor();
  assert.equal(await page.evaluate(() => window.scrollY), 0);
  assert.equal(await page.locator("#sample-seed").count(), 0);
  await page.locator("#damage-timeline .chart-point").nth(40).press("Enter");
  await page.locator(".interval-note").filter({ hasText: "Seed 42" }).waitFor();
  const seek = page.getByRole("slider", { name: "Sample time" });
  const cursor = await seek.inputValue();
  assert.ok(Number(cursor) > 0);
  await page.locator("#tab-results").click();
  await page.locator("#tab-sample").click();
  assert.equal(await seek.inputValue(), cursor);
  const interval = page.getByRole("button", { name: "Select interval" });
  const before = await interval.textContent();
  await page.getByRole("button", { name: "Zoom in", exact: true }).click();
  assert.notEqual(await interval.textContent(), before);
  await interval.click();
  await page.locator("#interval-dialog [name=from]").fill("10");
  await page.locator("#interval-dialog [name=to]").fill("20");
  await page.locator("#interval-dialog .run-button").click();
  assert.equal(await interval.textContent(), "10 – 20 s");
  await page
    .locator(".rotation-window")
    .getByText("Full", { exact: true })
    .click();
  const grouped = page.locator(".action-marker[aria-haspopup]");
  assert.equal(await page.getByLabel("Group dense actions").isChecked(), false);
  assert.equal(await grouped.count(), 0);
  await page.getByLabel("Group dense actions").check();
  await grouped.first().click();
  const popup = page.locator(".action-options");
  assert.equal(await page.locator("dialog:modal").count(), 0);
  const event = popup.locator("button[data-event]").nth(1);
  assert.match(await event.locator("b").innerText(), /^[ASBQ·]$/);
  const expected = Math.round(
    parseFloat(await event.locator("time").innerText()) * 1e6,
  );
  await event.click();
  assert.equal(
    Number(await page.locator(".replay-seek").inputValue()),
    expected,
  );
  await page.getByLabel("Group dense actions").uncheck();
  assert.equal(await grouped.count(), 0);
  await page.getByLabel("Group dense actions").check();
  assert.ok(await grouped.count());
}
