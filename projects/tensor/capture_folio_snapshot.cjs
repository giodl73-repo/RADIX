/** Capture reviewed browser lessons for portable HTML and illustrated Markdown. */
const {mkdir, readFile, writeFile} = require("node:fs/promises");
const {createHash} = require("node:crypto");
const {join, resolve} = require("node:path");
const {pathToFileURL} = require("node:url");

async function main() {
  const [folio, edge, directory, ...names] = process.argv.slice(2);
  if (!folio || !edge || !directory) {
    throw new Error("Usage: node capture_folio_snapshot.cjs FOLIO_CHECKOUT BROWSER_EXE SNAPSHOT_DIRECTORY [LESSON.html ...]");
  }
  const {chromium} = require(resolve(folio, "node_modules/playwright"));
  const katex = require(resolve(folio, "node_modules/katex"));
  const browser = await chromium.launch({executablePath:edge});
  try {
    const page = await browser.newPage({viewport:{width:960,height:950}, deviceScaleFactor:1.5});
    const catalog = JSON.parse(await readFile(join(__dirname,"lesson-scores.json"),"utf8"));
    for (const name of names) {
      if (!Object.hasOwn(catalog, name)) throw new Error("Unknown lesson: " + name);
    }
    for (const [name, review] of Object.entries(catalog)) {
      if (names.length && !names.includes(name)) continue;
      const source = join(__dirname, name);
      const sha = createHash("sha256").update((await readFile(source,"utf8")).replace(/\r\n/g,"\n")).digest("hex");
      if (sha !== review.reviewed_sha256) throw new Error("Review the changed lesson before capture: " + name);
      const destination = join(directory,name.replace(/\.html$/,""));
      await page.goto(pathToFileURL(source).href);
      await page.evaluate(() => document.fonts.ready);
      const pictures = page.locator("main svg");
      const count = await pictures.count();
      await mkdir(destination,{recursive:true});
      // Capture the comparison behind each prediction, then restore the
      // original reading state before saving the script-free edition.
      const revealed = await page.locator("main details:not([open]):has(svg)").elementHandles();
      try {
        for (const panel of revealed) await panel.evaluate(node => { node.open = true; });
        for (let index = 0; index < count; index++) {
          await pictures.nth(index).screenshot({path:join(destination,index+".png")});
        }
      } finally {
        for (const panel of revealed) await panel.evaluate(node => { node.open = false; });
      }
      const annotations = await page.locator("main [data-tex], main [data-tex-display]").evaluateAll(
        nodes=>nodes.map(node=>({tex:node.dataset.texDisplay ?? node.dataset.tex,
                                display:node.hasAttribute("data-tex-display")}))
      );
      const formulas = annotations.map(({tex, display})=>({
        tex, display, mathml:katex.renderToString(tex,{displayMode:display,output:"mathml",trust:false})
      }));
      await writeFile(join(destination,"math.json"),JSON.stringify(formulas));
      await writeFile(join(destination,"rendered.html"),await page.content());
      await writeFile(join(destination,"reviewed-sha256.txt"),sha+"\n");
      console.log(name+": "+count+" figures, "+formulas.length+" formulas");
    }
  } finally {
    await browser.close();
  }
}

main().catch(error => { console.error(error.message); process.exitCode = 1; });
