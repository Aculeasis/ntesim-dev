// Opt-in translation review. English UI phrases are their own keys.
import { readFileSync, existsSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { createRequire } from "node:module";
import assert from "node:assert/strict";
import { dynamicLabels } from "../web/src/domain/locale.ts";
import { buildReference } from "../web/reference.ts";

const ts = createRequire(new URL("../cache/web/package.json", import.meta.url))(
  "typescript",
);
const [command, code] = process.argv.slice(2);
if (
  !["diff", "check"].includes(command) ||
  !/^[a-z]{2,3}(-[A-Za-z0-9]+)*$/.test(code ?? "")
)
  throw Error("Usage: node tools/localization.mjs diff|check LANGUAGE");
const dir = "web/src/locales/" + code;
const read = (p) => readFileSync(p, "utf8");
const json = (p) => {
  if (command === "diff" && p.startsWith(dir + "/") && !existsSync(p))
    return {};
  return JSON.parse(read(p));
};
const git = (...args) => execFileSync("git", args, { encoding: "utf8" });
const generated = "web/src/generated/";
const guide = "docs/" + code + ".NTE_DSL.md";
const labelFile = "web/src/domain/reports/resource-label.ts";
const resourceIds = new Set();

function collectResources(table) {
  if (!table || !ts.isObjectLiteralExpression(table))
    throw Error(`Expected a resource label table in ${labelFile}`);
  for (const entry of table.properties) {
    if (
      !ts.isPropertyAssignment(entry) ||
      !(ts.isStringLiteral(entry.name) || ts.isIdentifier(entry.name))
    )
      throw Error(
        `Expected a literal resource ID in ${labelFile}: ${entry.getText()}`,
      );
    const id = entry.name.text;
    const value = entry.initializer;
    const marked =
      ts.isCallExpression(value) && value.expression.getText() === "msg";
    const text = marked ? value.arguments[0] : value;
    if (
      !text ||
      !ts.isStringLiteralLike(text) ||
      !text.text.trim() ||
      // Awakening codes such as A5 are displayed verbatim.
      (!marked && !/^A\d+$/.test(text.text))
    )
      throw Error(`Use msg("English label") for ${id} in ${labelFile}`);
    resourceIds.add(id);
  }
}

const counts = new Set();
function phrases() {
  const keys = new Set(dynamicLabels);
  const files = git(
    "ls-files",
    "--cached",
    "--others",
    "--exclude-standard",
    "--",
    "web/src",
  )
    .trim()
    .split("\n");
  for (const file of files) {
    if (
      !/\.tsx?$/.test(file) ||
      !existsSync(file) ||
      file.includes("/locales/")
    )
      continue;
    const text = read(file);
    const tree = ts.createSourceFile(file, text, ts.ScriptTarget.Latest, true);
    function visit(node) {
      if (
        file === labelFile &&
        ts.isVariableDeclaration(node) &&
        node.name.getText() === "resources"
      )
        collectResources(node.initializer);
      if (
        ts.isCallExpression(node) &&
        ts.isIdentifier(node.expression) &&
        node.expression.text === "plural"
      )
        counts.add(node.arguments[2].text);
      if (
        ts.isCallExpression(node) &&
        ts.isIdentifier(node.expression) &&
        ["tr", "msg"].includes(node.expression.text)
      ) {
        const first = node.arguments[0];
        if (first && ts.isStringLiteralLike(first)) keys.add(first.text);
      }
      if (ts.isStringLiteral(node)) {
        const parent = node.parent;
        if (
          ts.isPropertyAssignment(parent) &&
          parent.initializer === node &&
          (file.endsWith("/source-label.ts") ||
            file.endsWith("/action-role.ts") ||
            (file.endsWith("/energy-sources.ts") &&
              parent.name.getText() === "label"))
        )
          keys.add(node.text);
        if (
          ts.isArrayLiteralExpression(parent) &&
          ((file.endsWith("/elements.ts") && parent.elements[1] === node) ||
            (file.endsWith("/snippets.ts") && parent.elements[0] === node))
        )
          keys.add(node.text);
      }
      ts.forEachChild(node, visit);
    }
    visit(tree);
  }
  keys.delete("QTE");
  return Object.fromEntries([...keys].sort().map((key) => [key, key]));
}

let problems = 0;
function compare(group, en, translation) {
  const params = (s) =>
    s
      .match(/\{\w+\}/g)
      ?.sort()
      .join() ?? "";
  for (const [key, value] of Object.entries(en)) {
    const translated = translation[key];
    if (
      !Object.hasOwn(translation, key) ||
      typeof translated !== "string" ||
      !translated.trim()
    ) {
      console.log("Missing", group, key, value === key ? "" : value);
      problems++;
    } else if (params(value) !== params(translated)) {
      console.log("Parameters", group, key, value, translated);
      problems++;
    }
  }
  for (const key of Object.keys(translation))
    if (!Object.hasOwn(en, key)) {
      console.log("Obsolete", group, key);
      problems++;
    }
}
const names = json(generated + "names.json"),
  catalog = json(generated + "catalog.json");
const game = json(dir + "/game.json");
for (const group of ["characters", "abilities", "weapons", "sets"])
  compare(group, names[group] ?? catalog[group], game[group] ?? {});
compare(
  "events",
  json(generated + "messages.json"),
  json(dir + "/messages.json"),
);
compare("ui", phrases(), json(dir + "/ui.json"));
const resourceSources = JSON.parse(
  execFileSync(
    process.platform === "win32" ? "python" : "python3",
    ["tools/locale_resources.py"],
    { encoding: "utf8" },
  ),
);
for (const [id, source] of Object.entries(resourceSources)) {
  if (!resourceIds.has(id)) {
    console.log("Missing resource label", id, "from", source, "in", labelFile);
    problems++;
  }
}
for (const id of resourceIds) {
  if (!Object.hasOwn(resourceSources, id)) {
    console.log("Obsolete resource label", id, "in", labelFile);
    problems++;
  }
}
const plurals = json(dir + "/plurals.json");
const categories = new Intl.PluralRules(code).resolvedOptions()
  .pluralCategories;
for (const name of counts)
  compare(
    "plural " + name,
    Object.fromEntries(categories.map((c) => [c, c])),
    plurals[name] ?? {},
  );
for (const name of Object.keys(plurals))
  if (!counts.has(name)) {
    console.log("Obsolete plural", name);
    problems++;
  }
if (command === "diff") {
  for (const [translation, ...sources] of [
    [dir + "/game.json", generated + "names.json", generated + "catalog.json"],
    [dir + "/messages.json", generated + "messages.json"],
    [guide, "docs/NTE_DSL.md"],
  ]) {
    const base = git("log", "-1", "--format=%H", "--", translation).trim();
    if (base) process.stdout.write(git("diff", base, "--", ...sources));
    else
      console.log(
        "No review commit for",
        translation,
        "— review",
        sources.join(", "),
      );
  }
} else {
  const { scripts } = json("presets/studio/index.json");
  function structure(file) {
    const nodes = buildReference(read(file), scripts).content;
    return nodes.flatMap(function visit(node) {
      if (typeof node === "string") return [];
      if (node.tag === "sample") return [[node.language, node.source]];
      const links = node.children.flatMap(visit);
      return "id" in node ? [[node.tag, node.id], ...links] : links;
    });
  }
  assert.deepEqual(
    structure(guide),
    structure("docs/NTE_DSL.md"),
    "Reference anchors, links or code examples differ",
  );
  if (problems) process.exitCode = 1;
  else
    console.log(
      "Verified",
      code,
      "catalogs, replay resources, parameters, guide anchors, links and samples.",
    );
}
