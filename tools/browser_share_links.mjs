import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { instrument } from "./browser_support.mjs";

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
    await from.setViewportSize({ width: 1440, height: 1000 });

    const shared = "# shared Ψ 漢字 😀\nset_blalala(1);\n";
    const expectedDiagnostic = /Unknown built-in 'set_blalala'/;
    const scriptInput = from.locator("#script-input");
    await scriptInput.fill(shared);
    await from.locator("#diagnostics").getByText(expectedDiagnostic).waitFor();
    await from.locator("#tools-btn").click();
    const downloading = from.waitForEvent("download");
    await from.getByRole("menuitem", { name: "Export script" }).click();
    const download = await downloading;
    const buffer = fs.readFileSync(await download.path());
    assert.equal(buffer.toString("utf8"), shared);
    await scriptInput.fill("# replace before import\n");
    await from.locator("#tools-btn").click();
    await from.locator("#import-input").setInputFiles({
      name: download.suggestedFilename(),
      mimeType: "text/plain",
      buffer,
    });
    await from.locator("#tools-dialog").waitFor({ state: "hidden" });
    assert.equal(await scriptInput.inputValue(), shared);
    await from.reload();
    await from.locator("#diagnostics").getByText(expectedDiagnostic).waitFor();
    assert.equal(await scriptInput.inputValue(), shared);
    await from.locator("#tools-btn").click();
    await from.getByRole("menuitem", { name: "Copy script link" }).click();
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
        if (localStorage.getItem(key) === null) {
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
    await to.goto(scriptLink);
    await waitForSource(shared);
    await diagnostic.waitFor();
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
    await to.goto(scriptLink);
    await waitForSource(shared);
    await to.locator("#script-input").fill(shared + "# accepted edit\n");
    await editable.click();
    await to.waitForFunction(() => !location.hash);
    await to.reload();
    await waitForSource(shared + "# accepted edit\n");
    assert.equal(await editable.count(), 0);
  } finally {
    await recipient.close();
    await sender.close();
  }
}
