/** Exercise the study guides and the proof book with Playwright, using only local files. */
const assert = require("node:assert/strict");
const {readFileSync} = require("node:fs");
const {join, resolve, relative, isAbsolute, sep} = require("node:path");

const origin = "http://tensor.invalid/";
const metadata = JSON.parse(readFileSync(join(__dirname, "study-routes.json"), "utf8"));

async function freshPage(browser, width, javaScriptEnabled, errors) {
  const page = await browser.newPage({viewport:{width, height:890}, javaScriptEnabled});
  page.setDefaultTimeout(6000);
  page.on("pageerror", err => errors.push(err.message));
  // A single intercepted origin gives every guide the same isolated progress store.
  await page.route("**/*", async route => {
    const url = new URL(route.request().url());
    if (url.origin + "/" !== origin) return route.abort();
    const file = resolve(__dirname, "." + decodeURIComponent(url.pathname));
    const rel = relative(__dirname, file);
    if (isAbsolute(rel) || rel.startsWith(".." + sep)) return route.abort();
    if (rel === "favicon.ico") return route.fulfill({status:204});
    return route.fulfill({path:file});
  });
  return page;
}

async function followPath(page, path, js) {
  const track = "#" + path.id.replace(/-path$/, "-track");
  const numbers = path.stops.flatMap(s => s.lessons);
  await page.goto(origin + path.id + ".html");
  const list = page.locator("[data-lessons] ol li");
  assert.equal(await list.count(), numbers.length);
  await list.locator("a").first().click();
  for (const [i, n] of numbers.entries()) {
    const header = page.locator(track);
    await header.waitFor();
    assert((await header.innerText()).includes((i+1) + " of " + numbers.length), path.id + " " + n);
    assert(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth+1), "width at " + n);
    const footer = page.locator("main .tensor-track");
    if (js) await footer.locator("input").check();
    if (i+1 < numbers.length) {
      const next = (js ? footer : header).locator("a[aria-label^=Next]");
      assert.equal(await next.innerText(), "Next · " + numbers[i+1]);
      await next.click();
    }
  }
  await page.locator(track + " a").first().click();
  await page.waitForURL(origin + path.id + ".html#stage-" + path.stops.length);
  if (js) {
    assert.equal(await list.locator("input:checked").count(), numbers.length);
    // Check that the main course recognizes a completion made on this shorter path.
    await page.goto(origin + "curriculum.html");
    await page.locator("#lesson-find").fill(String(numbers[0]));
    const match = page.locator("[data-lessons] li:visible");
    assert.equal(await match.count(), 1);
    assert(await match.locator("input").isChecked());
  }
}

function layoutProblems() {
  const problems = [];
  if (document.documentElement.scrollWidth > innerWidth+1) problems.push("page overflow");
  const formula = document.querySelector("main .math");
  const math = formula.querySelector("math");
  if (!math || math.scrollWidth > formula.clientWidth+1) problems.push("equation width");
  if (math && parseFloat(getComputedStyle(math).fontSize)<15) problems.push("small math");
  const svgs = document.querySelectorAll("main svg");
  if (svgs.length<2) problems.push("missing comparison");
  for (const svg of svgs) {
    const frame = svg.viewBox.baseVal, seen = [];
    if (svg.clientWidth<210 || !svg.getAttribute("aria-label")) problems.push("diagram size or label");
    for (const text of svg.querySelectorAll("text")) {
      const box = text.getBBox();
      if (box.x < -1 || box.y < -1 || box.x+box.width > frame.width+1 || box.y+box.height > frame.height+1)
        problems.push("label clipped at " + text.textContent);
      if (seen.some(b => box.x+1 < b.x+b.width && b.x+1 < box.x+box.width &&
          box.y+1 < b.y+b.height && b.y+1 < box.y+box.height))
        problems.push("label overlap at " + text.textContent);
      seen.push(box);
    }
  }
  return problems;
}

async function checkProofBook(page, width, errors) {
  await page.goto(origin + "proof-book.html");
  const list = page.locator("[data-lessons] li a");
  const hrefs = await list.evaluateAll(items => items.map(a => a.href));
  assert.equal(hrefs.length, 100);
  assert.equal(new Set(hrefs).size, 100);
  await page.locator("#lesson-find").fill("400");
  assert.equal(await page.locator("[data-lessons] li:visible").count(), 1);
  await page.locator("[data-next]").click();
  assert.equal(page.url(), hrefs.at(-1));
  for (const [i,url] of hrefs.entries()) {
    await page.goto(url);
    assert.equal(await page.locator("main details[open]").count(), 0, url);
    const concept = page.locator("main .premise a");
    assert(await concept.isVisible(), url);
    await concept.click();
    const card = page.locator("article:target");
    assert(await card.locator(".illustration").isVisible(), url);
    assert((await card.locator("a").innerText()).includes("· " + (i+301) + " ·"), url);
    await card.locator("a").click();
    await page.waitForURL(url);
    assert.equal(await page.locator(".tensor-track:visible").count(), 0, url);
    for (const kind of ["compare","hint","solution"]) {
      await page.locator("details."+kind+" summary").focus();
      await page.keyboard.press("Enter");
    }
    assert.equal(await page.locator("main details[open]").count(), 3, url);
    for (const problem of await page.evaluate(layoutProblems)) errors.push([width, i+301, problem]);
  }
  console.log(width + " px · " + hrefs.length + " proofs, visible concept links and keyboard reveals");
}

async function main() {
  const [folio, executablePath] = process.argv.slice(2);
  if (!folio || !executablePath) throw Error("Usage: node check_study_browser.cjs FOLIO_CHECKOUT BROWSER_EXE");
  const {chromium} = require(resolve(folio, "node_modules/playwright"));
  const browser = await chromium.launch({executablePath});
  const errors = [];
  try {
    for (const js of [true,false]) {
      const page = await freshPage(browser, 375, js, errors);
      for (const path of [metadata.path, metadata.proof_path]) await followPath(page, path, js);
      await page.goto(origin + "teach-the-dictionary.html");
      await page.locator('main a[href="seven-columns.html"]').click();
      assert.equal(page.url(), origin + "seven-columns.html");
      console.log("Both paths and Volume III to IV with JavaScript " + (js ? "on" : "off"));
      await page.close();
    }
    for (const width of [360,1250]) {
      const page = await freshPage(browser, width, true, errors);
      await checkProofBook(page, width, errors);
      await page.close();
    }
  } finally {
    await browser.close();
  }
  assert.deepEqual(errors.slice(0,10), []);
}

main().catch(error => { console.error(error); process.exitCode = 1; });
