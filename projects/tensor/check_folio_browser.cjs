/** Check portable reading views before a server or a Drive mount is available.
 * Uses the staged HTML bytes in an isolated iframe and the Folio reading message.
 * Run check_publication.py first for file hashes and catalog invariants.
 */
const {readFileSync} = require("node:fs");
const {resolve, relative, sep, isAbsolute} = require("node:path");
const assert = require("node:assert/strict");

const modes = [
  {width:356, scripts:false, columns:"one", scale:100},
  {width:356, scripts:true, columns:"one", scale:100},
  {width:1220, scripts:true, columns:"two", scale:80}
];

function inspectDocument({scripts, columns, section, structured, links}) {
  const issues = [];
  const live = scripts && section === "Lessons";
  const main = document.querySelector(live ? "main[data-folio-live]" : "main:not([data-folio-live])");
  const visible = node => Boolean(node?.getClientRects().length);
  if (!visible(main)) return ["missing or hidden reading content"];
  if (document.documentElement.dataset.folioColumns !== columns && scripts) issues.push("reading message");
  if (columns === "two" && getComputedStyle(main).columnCount !== "2") issues.push("column reflow");
  if (section === "Lessons" && [...document.querySelectorAll("main")].filter(visible).length !== 1) {
    issues.push("conflicting reading surfaces");
  }
  if (structured && main.querySelector("details[open]")) issues.push("answer starts open");
  for (const detail of main.querySelectorAll("details")) detail.open = true;
  if (structured) {
    if (main.querySelectorAll("details[open]").length !== 3) issues.push("disclosures");
    if (main.querySelectorAll("svg").length < 2) issues.push("comparison diagrams");
    if (main.querySelectorAll("math").length !== 1) issues.push("display equation");
    if (!visible(main.querySelector(".solution p"))) issues.push("hidden solution");
  }
  if (main.querySelector(".katex-error")) issues.push("math rendering");
  if (document.documentElement.scrollWidth > innerWidth+2) issues.push("horizontal scrolling");
  for (const node of main.querySelectorAll(".lesson-equation, .math")) {
    if (Math.max(node.scrollWidth, node.querySelector("math")?.scrollWidth ?? 0) > node.clientWidth+2) {
      issues.push("equation wider than its container");
    }
  }
  for (const svg of main.querySelectorAll("svg")) {
    const box = svg.getBoundingClientRect();
    if (box.width < 100 || box.height < 2) issues.push("unreadable graphic");
    if (columns === "two" && box.width > innerWidth/2) issues.push("graphic beyond its column");
  }
  for (const lab of main.querySelectorAll(".lab")) {
    if (scripts) {
      if (!visible(lab.querySelector("fieldset"))) issues.push("experiment controls missing");
    } else {
      // Earlier tensor figures explain the fixed example in the caption.
      const answer = lab.querySelector(".static-answer") ?? lab.querySelector("figcaption");
      if (!visible(answer) || !answer.textContent.trim()) issues.push("static explanation missing");
      if (!visible(lab.querySelector("svg[aria-label]"))) issues.push("static lab figure missing");
    }
  }
  if (live && links.length) {
    const ids = [...new Set([...main.querySelectorAll("a[data-folio-link]")].map(a => a.dataset.folioLink))];
    if (!ids.length || (structured && ids.join() !== links.join())) issues.push("linked work IDs");
  }
  return issues;
}

async function readBatch(context, mode, rows, drive, structuredIds, failures) {
  const page = await context.newPage();
  let work = "";
  page.setDefaultTimeout(7000);
  page.on("pageerror", error => failures.push([work, error.message]));
  // Use a disposable web origin for both the host and the sandboxed frame.
  // Every request is fulfilled from disk. No preview server is required.
  const origin = "http://tensor.invalid/";
  await page.route(origin, route => route.fulfill({
    contentType:"text/html",
    body:'<!doctype html><iframe title="Test edition" style="border:0;height:900px"></iframe>'
  }));
  await page.goto(origin);
  const frame = page.frames()[1];
  const files = new Map();
  await page.route(origin+"edition/**", route => {
    const file = files.get(route.request().url());
    return file ? route.fulfill({path:file, contentType:"text/html; charset=utf-8"}) : route.abort();
  });
  for (const row of rows) {
    work = row.work_id;
    const file = resolve(drive, row.portable_html.path);
    const rel = relative(drive, file);
    assert(!isAbsolute(rel) && !rel.startsWith(".." + sep) && rel !== "..", "edition outside staging folder");
    const url = origin+"edition/"+encodeURIComponent(work);
    files.set(url, file);
    await page.locator("iframe").evaluate((iframe, {url, mode}) => new Promise((done, fail) => {
      const timeout = setTimeout(() => fail(new Error("edition load timeout")), 10000);
      iframe.style.width = mode.width + "px";
      iframe.sandbox = mode.scripts ? "allow-scripts" : "";
      iframe.onload = () => {
        clearTimeout(timeout);
        if (mode.scripts) iframe.contentWindow.postMessage({
          type:"folio.lesson-reading.v1", textScale:mode.scale, columns:mode.columns
        }, "*");
        done();
      };
      iframe.src = url;
    }), {url, mode});
    if (mode.scripts) {
      await frame.waitForFunction(cols => document.documentElement.dataset.folioColumns === cols, mode.columns);
    }
    const issues = await frame.evaluate(inspectDocument, {
      ...mode, section:row.section, structured:structuredIds.has(work), links:row.portable_html.links
    });
    if (issues.length) failures.push([work, issues]);
  }
  await page.close();
}

async function main() {
  const [folio, executablePath, drive, catalog] = process.argv.slice(2);
  if (!catalog) throw Error("Usage: node check_folio_browser.cjs FOLIO_CHECKOUT BROWSER_EXE DRIVE_FOLDER CATALOG");
  const {chromium} = require(resolve(folio, "node_modules/playwright"));
  const {rows} = JSON.parse(readFileSync(catalog, "utf8"));
  const {units} = JSON.parse(readFileSync(resolve(__dirname, "study-routes.json"), "utf8"));
  const index = new Map(rows.map(row => [row.work_id, row]));
  const structuredIds = new Set(units.flatMap(unit => index.get("tensor.route."+unit.id).portable_html.links));
  assert.equal(structuredIds.size, units.length * 10);
  const browser = await chromium.launch({executablePath});
  try {
    for (const mode of modes) {
      const context = await browser.newContext({viewport:{width:Math.max(mode.width, 390), height:920}});
      const failures = [];
      await context.route("**/*", route => route.abort());
      const batches = [0, 1, 2].map(k => rows.filter((_, i) => i % 3 === k));
      await Promise.all(batches.map(batch => readBatch(context, mode, batch, drive, structuredIds, failures)));
      await context.close();
      console.log(mode.width+" px, scripts "+(mode.scripts ? "on" : "off")+", "+mode.columns+
                  " column(s) · "+rows.length+" works, "+failures.length+" findings");
      assert.deepEqual(failures.slice(0, 10), []);
    }
  } finally {
    await browser.close();
  }
}

main().catch(error => { console.error(error); process.exitCode = 1; });
