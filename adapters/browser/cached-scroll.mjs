// EXP031/032 synthetic component screens; no full-workload or memory acceptance.
import { createRequire } from 'node:module';
import { createServer } from 'node:http';
import { createHash } from 'node:crypto';
import { readFile, writeFile, mkdir } from 'node:fs/promises';
import { resolve, extname, sep } from 'node:path';
import { execFileSync } from 'node:child_process';

const root = resolve('target/exp026-artifacts-final/sparse-warm');
const consumer = 'C:/Users/giodl/.codex/worktrees/miser-read/icelines';
const output = resolve(process.argv[2]);
const batchRender = process.argv.includes('--batch-render-state');
const experiment = batchRender ? 'MISER-EXP-032' : 'MISER-EXP-031';
const sha = value => createHash('sha256').update(value).digest('hex');
const source = execFileSync('git', ['rev-parse', 'HEAD'], { encoding: 'utf8' }).trim();
if (execFileSync('git', ['status', '--porcelain'], { encoding: 'utf8' }).trim()) throw Error('Commit producer first');
await mkdir(output);
const { chromium } = createRequire(resolve(consumer, 'icelines-browser/package.json'))('@playwright/test');
const original = await readFile(resolve(root, 'src/viewport-table.js'), 'utf8');
const replaceOnce = (text, before, after) => {
  if (text.split(before).length !== 2) throw Error(`Ambiguous patch: ${before}`);
  return text.replace(before, after);
};
const completion = '        this.mode.disabled = false;\n        this.body.dataset.resultCount = String(rows.length);';
const candidate = batchRender ? replaceOnce(replaceOnce(original, completion + '\n', ''),
  '        this.draw(0, false);',
  '        try {\n            this.draw(0, false);\n        } finally {\n            this.mode.disabled = false;\n            this.body.dataset.resultCount = String(rows.length);\n        }') : replaceOnce(replaceOnce(original,
  'const tableTop = this.body.getBoundingClientRect().top + window.scrollY;',
  'const bodyTop = this.body.getBoundingClientRect().top;\n        const scrollY = window.scrollY;\n        const tableTop = bodyTop + scrollY;'),
  'if (window.scrollY > tableTop + ROW_HEIGHT)', 'if (scrollY > tableTop + ROW_HEIGHT)');
await writeFile(resolve(output, 'baseline-viewport.js'), original);
await writeFile(resolve(output, 'candidate-viewport.js'), candidate);
const served = {};
const reports = [];
for (const [index, variant] of ['baseline', 'candidate', 'candidate', 'baseline'].entries()) {
  const dir = resolve(output, `run${index + 1}-${variant}`); await mkdir(dir);
  let browser, server, session, tracing = false;
  const events = [], errors = [];
  const report = { experiment, diagnostic: true, synthetic: true,
    acceptance_eligible: false, source, variant, completed: false, snapshots: [], renders: [] };
  try {
    server = createServer(async (request, response) => {
      try {
        const path = decodeURIComponent(new URL(request.url, 'http://localhost').pathname);
        if (path === '/favicon.ico') { response.writeHead(204).end(); return; }
        const file = resolve(root, path.slice(1) || 'index.html');
        if (!file.startsWith(root + sep)) throw Error('Outside artifact');
        let data = await readFile(file);
        if (file === resolve(root, 'index.html')) data = Buffer.from(replaceOnce(data.toString(), '<script type="module" src="./src/main.js"></script>', ''));
        if (file === resolve(root, 'src/viewport-table.js')) data = Buffer.from(variant === 'candidate' ? candidate : original);
        const key = `${variant}:${path}`;
        if (served[key] && served[key] !== sha(data)) throw Error('Served bytes changed');
        served[key] = sha(data);
        response.writeHead(200, { 'Content-Type': ({ '.html': 'text/html', '.js': 'application/javascript', '.css': 'text/css' })[extname(file)] || 'application/octet-stream', 'Cache-Control': 'no-store' }).end(data);
      } catch (error) { errors.push(String(error)); response.writeHead(404).end(); }
    });
    await new Promise(accept => server.listen(0, '127.0.0.1', accept));
    browser = await chromium.launch({ channel: 'chromium', headless: true });
    report.browser = browser.version();
    const context = await browser.newContext({ viewport: { width: 1280, height: 800 }, serviceWorkers: 'block' });
    const page = await context.newPage();
    page.on('pageerror', error => errors.push(String(error)));
    await page.goto(`http://127.0.0.1:${server.address().port}/`);
    await page.evaluate(async () => {
      const { ViewportTable } = await import('/src/viewport-table.js');
      const table = new ViewportTable(document.querySelector('#rows'), document.querySelector('#head'), row => { globalThis.opened = row.player_id; }, document.querySelector('#table-view'));
      const rows = Array.from({ length: 1000 }, (_, i) => ({ player_id: i + 1, name: `Synthetic Player ${i + 1}`, team: i % 2 ? 'AAA' : 'BBB', gp: 82, goals: i % 40, assists: i % 70, points: i % 110, pace_82: i % 110, wins: i % 50, save_pct: .915, gaa: 2.5 }));
      const calls = []; let id = 0, parent;
      for (const method of ['render', 'draw']) {
        const original = ViewportTable.prototype[method];
        ViewportTable.prototype[method] = function (...args) {
          const call = { id: ++id, method, parent: parent ?? null }; calls.push(call);
          const previous = parent; parent = call.id;
          performance.mark(`exp031_${call.id}_${method}_begin`);
          try { return original.apply(this, args); }
          finally { performance.mark(`exp031_${call.id}_${method}_end`); parent = previous; }
        };
      }
      globalThis.fixture = { table, rows, calls };
    });
    session = await context.newCDPSession(page);
    await session.send('Performance.enable');
    session.on('Tracing.dataCollected', data => events.push(...data.value));
    await session.send('Tracing.start', { categories: '-*,__metadata,blink.user_timing,devtools.timeline,disabled-by-default-devtools.timeline', transferMode: 'ReportEvents' });
    tracing = true;
    report.metrics_before = await session.send('Performance.getMetrics');
    const actions = ['initial', 'same', 'scroll', 'reverse', 'focus', 'filter', 'all', 'goalie', 'empty', 'refill', 'keyboard', 'resize', 'beforeprint', 'afterprint'];
    for (const action of actions) {
      if (action === 'resize') await page.setViewportSize({ width: 900, height: 650 });
      await page.evaluate(action => {
        const { table, rows } = fixture;
        if (action === 'initial' || action === 'same' || action === 'refill') { table.suspend(); table.render(rows, false); }
        if (action === 'scroll') window.scrollTo(0, 30000);
        if (action === 'reverse') { table.suspend(); table.render([...rows].reverse(), false); }
        if (action === 'focus') { table.focus(table.end - 1); }
        if (action === 'filter') { table.suspend(); table.render(rows.slice(0, 120), false); }
        if (action === 'all') { table.mode.value = 'all'; table.mode.dispatchEvent(new Event('change')); table.render(rows, false); }
        if (action === 'goalie') table.render(rows.slice(0, 75), true);
        if (action === 'empty') table.render([], false);
        if (action === 'keyboard') { table.mode.value = 'scroll'; table.mode.dispatchEvent(new Event('change')); table.focus(table.end - 1); document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key: 'Tab', bubbles: true, cancelable: true })); }
        if (action === 'beforeprint' || action === 'afterprint') window.dispatchEvent(new Event(action));
      }, action);
      await page.evaluate(() => new Promise(accept => requestAnimationFrame(() => requestAnimationFrame(accept))));
      report.snapshots.push(await page.evaluate(action => ({ action, start: fixture.table.start, end: fixture.table.end, count: fixture.table.rows.length, goalie: fixture.table.goalie, mode: fixture.table.mode.value, disabled: fixture.table.mode.disabled, pending: fixture.table.pending, opened: globalThis.opened ?? null, active: document.activeElement?.outerHTML, scroll_y: scrollY, height: document.documentElement.scrollHeight, table: document.querySelector('#rows').closest('table').outerHTML }), action));
    }
    report.renders = await page.evaluate(() => fixture.calls);
    report.metrics_after = await session.send('Performance.getMetrics');
    const complete = new Promise(accept => session.once('Tracing.tracingComplete', accept));
    await session.send('Tracing.end'); report.trace_complete = await complete; tracing = false;
    if (batchRender) report.failure_probe = await page.evaluate(() => {
      const { table, rows } = fixture;
      const draw = table.draw;
      table.suspend();
      table.draw = () => { throw Error('simulated draw failure'); };
      let error;
      try { table.render(rows.slice(0, 3), false); }
      catch (caught) { error = caught.message; }
      finally { table.draw = draw; }
      return { error, disabled: table.mode.disabled, pending: table.pending,
        result_count: table.body.dataset.resultCount, rows: table.rows.length, goalie: table.goalie };
    });
    report.completed = true;
  } catch (error) { report.error = String(error.stack); }
  finally {
    if (tracing) {
      const complete = new Promise(accept => session.once('Tracing.tracingComplete', accept));
      await session.send('Tracing.end'); report.trace_complete = await complete;
    }
    if (browser) await browser.close();
    if (server) await new Promise(accept => server.close(accept));
    report.errors = errors;
    await writeFile(resolve(dir, 'trace.json'), JSON.stringify({ traceEvents: events }) + '\n');
    await writeFile(resolve(dir, 'report.json'), JSON.stringify(report, null, 2) + '\n');
  }
  reports.push(report);
  console.log(`run${index + 1} ${variant}: ${report.completed}, ${report.renders.length} calls`);
  if (!report.completed || errors.length || report.trace_complete?.dataLossOccurred) throw Error(`Retained failed run ${index + 1}`);
}
await writeFile(resolve(output, 'provenance.json'), JSON.stringify({ experiment, source, served_sha256: served, order: reports.map(r => r.variant) }, null, 2) + '\n');
