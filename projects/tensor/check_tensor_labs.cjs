/** Exercise each authored lab state and its no-script starting diagram. */
const assert = require("node:assert/strict");
const {join, resolve} = require("node:path");
const {pathToFileURL} = require("node:url");

const signs = x => String(x).replace("-", "−");
const traceTable = new Map([
  [3,0], [5,-2], [7,0], [11,0], [13,6], [17,2], [19,0], [23,0], [29,-10],
  [31,0], [37,-2], [41,10], [43,0], [47,0], [59,0], [67,0], [71,0], [83,0], [97,18],
]);
const proofChecks = {
  "seven-columns": ([p, x]) => {
    const heights = u => Array.from({length:p}, (_,i) => i*i%p)
      .filter(b => b === ((u**3-u)%p+p)%p).length;
    const u = x%p, a = heights(u), b = heights(p-u);
    return (u ? "Pair total " + (a+b) + " = " + a + " + " + b : "Only one column, height 1")
      + ". The affine count is " + (p-traceTable.get(p)) + ".";
  },
  "basic-open-windows": ([f,g]) => {
    const sets = [[0,0],[1,1],[0,1],[1,0],[0,1],[1,1]];
    const union = sets[f].map((x,i) => x | sets[g][i]);
    const intersection = sets[f].map((x,i) => x & sets[g][i]);
    return "Union size " + (union[0]+union[1]) + ". Intersection size " + (intersection[0]+intersection[1]) + ".";
  },
  "invert-a-branch": ([key]) => "keeps " + [9,4,4,8,0][key] + " of 9 samples",
  "matching-pairs": ([c,w]) => (2 + 2*Number(w===1) + Number(c!==3) + Number(c===w))
    + " compatible pairs.",
  "maps-as-tensors-workshop": ([k,u]) => "Coordinate " + signs(u/k) + " times (" + 2*k + ", " + k
    + ") gives (" + signs(2*u) + ", " + signs(u) + "). The output is (" + signs(2*(u-1)) + ", " + (u+6) + ").",
  "tensor-two-rings": ([k,a,b]) => {
    const agree = k===1 ? b===a*a-1 : Math.abs(a)===Math.abs(b);
    const reading = k===1 ? b+1 : b*b;
    return "First reading " + a*a + ". Second reading " + signs(reading) + ". The maps "
      + (agree ? "agree" : "disagree") + " on t.";
  },
  "specialize-a-parameter": ([a]) => "real roots = " + (1+Math.sign(a))
    + ", rational roots = " + (a===2 ? 0 : 1+Math.sign(a)) + ", dimension = 2",
  "find-the-unrepairable-power": ([d,i]) => {
    const charts = [i>=0, d-i>=0];
    return ["Neither chart", "First chart only", "Second chart only", "Both charts"]
      [Number(charts[0])+2*Number(charts[1])];
  },
  "one-budget-for-a-disk": ([percent,n]) => {
    const r = percent/100;
    const limit = {25:3,50:7,75:20,90:65}[percent];
    return "maximum is " + (r**(n+1)/(1-r)).toPrecision(4) + ". First N meeting 1/100 is " + limit + ".";
  },
  "what-can-a-late-factor-change": ([m,n]) => {
    // Count subsets independently of the polynomial-update order.
    let count = 0;
    for (let mask=0; mask<2**m; mask++) {
      let sum = 0;
      for (let i=0; i<m; i++) if (mask & (1 << i)) sum += i+1;
      if (sum===n) count++;
    }
    return "has " + count + " now and " + [1,1,1,2,2,3,4,5,6,8,10][n] + " finally";
  },
  "one-plus-a-sign": ([p,b]) => {
    const squares = new Set(Array.from({length:(p-1)/2}, (_,i) => (i+1)**2%p));
    const chi = b%p===0 ? 0 : squares.has(b%p) ? 1 : -1;
    return "Heights = " + (1+chi) + ". The sign is " + signs(chi) + ".";
  },
  "average-one-orbit": ([a,b]) => {
    const average = (a+b)/2;
    return "Fixed part (" + signs(average) + ", " + signs(average) + "). Discarded part ("
      + signs(a-average) + ", " + signs(b-average) + ").";
  },
  "workshop-decompose-a-tensor": ([n]) => {
    // Tensoring the trivial and sign lines by the plane gives a plane each.
    let a = 0, b = 1;
    for (let j=1; j<n; j++) [a,b] = [b,2*a+b];
    return "are " + a + ", " + a + " and " + b + ". Total dimension " + 2**n;
  },
  "workshop-the-two-sequences": ([p,n]) => {
    // Independent eigenvalue formula in polar coordinates.
    const theta = Math.acos(traceTable.get(p)/(2*Math.sqrt(p)));
    const s = Math.round(2 * p**(n/2)*Math.cos(n*theta));
    const h = Math.round(p**(n/2)*Math.sin((n+1)*theta)/Math.sin(theta));
    return "Power trace " + signs(s) + ", inverse coefficient " + signs(h) +
      ". Count over the field of size " + p**n + " is " + (p**n+1-s) + ".";
  },
  "workshop-prove-the-prime-match": ([p]) => {
    const number = signs(traceTable.get(p));
    return "the curve gives " + number + " and the product gives " + number
      + ". The denominators match. " + (p%4===3 ? "The proof predicts both zeros." : "This prime needs a separate argument.");
  },
};

const checks = {
  ...proofChecks,
  "expand-two-inputs": ([a, b]) => "= " + 26*a*b + ".",
  "flatten-the-cube": ([bits, slot]) => {
    // Nonzero entries are 000 and bits. Two independent columns require
    // the new bit to change both the row and part of the column.
    const mask = 1 << (2 - slot);
    return "rank is " + ((bits & mask) && (bits & ~mask) ? 2 : 1);
  },
  "one-vector-two-lists": ([w, h]) =>
    "Use " + 6/w + " horizontal steps of length " + w + " and " + 4/h + " vertical",
  "square-workshop": ([p]) => {
    const trace = new Map([[5,-2],[7,0],[11,0],[13,6],[17,2],[19,0],[23,0],[29,-10]]).get(p);
    return "get " + ((p+1)**2-trace**2) + " points";
  },
  "contract-in-order": ([j, k]) => {
    const gap = 2*k*(j+6) - 6*j*(k+2);
    if (!gap) return "orders cost the same";
    return (gap < 0 ? "AB" : "BC") + " first saves " + Math.abs(gap);
  },
  "no-closest-tensor": ([d]) => (3*d*d+1) + "/" + d**4,
};

function checkDiagram() {
  const svg = document.querySelector(".lab svg");
  const frame = svg.viewBox.baseVal;
  const labels = [];
  const problems = [];
  if (document.documentElement.scrollWidth > innerWidth+1) problems.push("page overflow");
  for (const t of svg.querySelectorAll("text")) {
    const r = t.getBBox();
    if (r.x < -1 || r.x+r.width > frame.width+1 || r.y < -1 || r.y+r.height > frame.height+1)
      problems.push("clipping at " + t.textContent);
    for (const other of labels) {
      if (r.x < other.x+other.width-1 && other.x < r.x+r.width-1 &&
          r.y < other.y+other.height-1 && other.y < r.y+r.height-1)
        problems.push("overlap at " + t.textContent);
    }
    labels.push(r);
  }
  return problems;
}

async function main() {
  const [folio, edge] = process.argv.slice(2);
  if (!folio || !edge) throw Error("Usage: node check_tensor_labs.cjs FOLIO_CHECKOUT BROWSER_EXE");
  const {chromium} = require(resolve(folio, "node_modules/playwright"));
  const browser = await chromium.launch({executablePath:edge});
  const errors = [];
  let tested = 0;
  try {
    for (const width of [360, 1250]) {
      const size = {width, height:900};
      const live = await browser.newPage({viewport:size});
      const still = await browser.newPage({viewport:size, javaScriptEnabled:false});
      live.on("pageerror", error => errors.push(error.message));
      for (const [id, expected] of Object.entries(checks)) {
        const url = pathToFileURL(join(__dirname, id + ".html")).href;
        for (const page of [live, still]) {
          await page.goto(url);
          await page.locator("details.compare summary").focus();
          await page.keyboard.press("Enter");
          assert.equal(await page.locator(".lab svg").isVisible(), true, id);
          assert.equal(await page.locator(".lab fieldset").isVisible(), page === live, id);
        }
        const svg = live.locator(".lab svg");
        const start = await still.locator(".lab svg").getAttribute("aria-label");
        assert.equal(await svg.getAttribute("aria-label"), start, id);
        if (id in proofChecks) {
          assert.equal(await still.locator(".static-answer").innerText(), start, id);
          assert.equal(await live.locator(".static-answer").isVisible(), false, id);
        }
        const options = await live.locator(".lab select").evaluateAll(
          list => list.map(s => Array.from(s.options, o => o.value)));
        const inputs = options.reduce(
          (acc, choices) => acc.flatMap(values => choices.map(c => [...values, c])), [[]]);
        for (const values of inputs) {
          for (const [i, value] of values.entries()) {
            await live.locator(".lab select").nth(i).selectOption(value);
          }
          const message = await live.locator(".lab output").innerText();
          assert(message.includes(expected(values.map(Number))), id + " " + values + " gave " + message);
          assert.equal(await svg.getAttribute("aria-label"), message, id);
          for (const failure of await live.evaluate(checkDiagram)) {
            errors.push([id, width, values, failure]);
          }
          tested++;
        }
        await live.locator(".lab button").focus();
        await live.keyboard.press("Enter");
        assert.equal(await svg.getAttribute("aria-label"), start, "Reset failed for " + id);
      }
      await live.close();
      await still.close();
    }
  } finally {
    await browser.close();
  }
  assert.deepEqual(errors.slice(0, 8), []);
  console.log(tested + " lab states verified across both widths, plus reset and script-free diagrams.");
}

main().catch(error => { console.error(error); process.exitCode = 1; });
