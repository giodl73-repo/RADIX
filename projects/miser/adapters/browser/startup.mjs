// Diagnostic-only, owned Chromium. Never substitutes for the full normal workload.
import { createRequire } from 'node:module';
import { createHash } from 'node:crypto';
import { createServer } from 'node:http';
import { readFile, writeFile, mkdir, stat } from 'node:fs/promises';
import { spawn, spawnSync } from 'node:child_process';
import { createInterface } from 'node:readline';
import { resolve, extname, sep } from 'node:path';
const args = process.argv.slice(2);
const option = key => { const i = args.indexOf(key); if (i < 0 || !args[i + 1]) throw new Error(`Missing ${key}`); return args[i + 1]; };
const consumer = resolve(option('--consumer')), root = resolve(option('--artifact')), output = resolve(option('--output'));
const allocatorDumps = args.includes('--allocator-dumps');
const fullWorkload = args.includes('--full-workload');
const retainFailedDumps = args.includes('--retain-failed-dumps');
if (retainFailedDumps && !fullWorkload) throw new Error('--retain-failed-dumps requires --full-workload');
if (fullWorkload && !allocatorDumps) throw new Error('--full-workload requires --allocator-dumps');
if (process.platform !== 'win32') throw new Error('Requires the existing Windows process sampler.');
await mkdir(output);
const { chromium, expect } = createRequire(resolve(consumer, 'icelines-browser/package.json'))('@playwright/test');
const info = JSON.parse(await readFile(resolve(root, 'build-info.json'), 'utf8'));
const shell = JSON.parse(await readFile(resolve(root, 'shell-manifest.json'), 'utf8'));
const check = spawnSync('python', [resolve(consumer, 'scripts/verify-browser-artifact.py'), root, info.commit, shell.build], { encoding: 'utf8' });
if (check.status !== 0) throw new Error(check.stderr || String(check.error));
const stopFile = resolve(output, 'stop-sampling'), samples = [], events = [], targets = [], versions = [];
let phase = 'diagnostic_blank', server, browserServer, browser, sampler, samplerExit, samplerFinished, browserSession, pageSession;
let tracing = false, traceComplete, failure, samplerError = '', traceUsage = 0;
const pause = ms => new Promise(accept => setTimeout(accept, ms));
const report = { completed: false, started_at: new Date().toISOString(), artifact: JSON.parse(check.stdout), build: info,
  retain_failed_dumps: retainFailedDumps,
  node: process.version, consumer_memory_source_sha256: createHash('sha256').update(await readFile(resolve(consumer, 'icelines-browser/e2e/memory.mjs'))).digest('hex'),
  allocator_dumps: allocatorDumps, workload_mode: fullWorkload ? 'full75' : 'startup',
  scope: (fullWorkload ? 'Instrumented full75 workload with additional allocator checkpoints; no startup idle/detail actions. Not normal memory acceptance or a causal allocation proof.' : 'Tracing-instrumented startup diagnostic with original browser launch and Windows sampler. Not a full75-package run, normal memory acceptance, causal allocation proof, or physical-phone evidence.'), snapshots: [] };
try {
  server = createServer(async (request, response) => {
    try {
      const path = decodeURIComponent(new URL(request.url, 'http://localhost').pathname), prefix = '/ICELINES/workbench/';
      if (!path.startsWith(prefix)) throw new Error('outside workbench');
      const file = resolve(root, path.slice(prefix.length) || 'index.html');
      if (!file.startsWith(root + sep) || !(await stat(file)).isFile()) throw new Error('invalid path');
      response.writeHead(200, { 'Content-Type': ({ '.html': 'text/html', '.js': 'application/javascript', '.css': 'text/css', '.json': 'application/json', '.wasm': 'application/wasm' })[extname(file)] || 'application/octet-stream', 'Cache-Control': 'no-store' }).end(await readFile(file));
    } catch { response.writeHead(404).end(); }
  });
  await new Promise(accept => server.listen(0, '127.0.0.1', accept));
  browserServer = await chromium.launchServer({ channel: 'chromium', headless: true });
  browser = await chromium.connect(browserServer.wsEndpoint());
  report.browser = browser.version(); report.root_process_id = browserServer.process().pid;
  sampler = spawn('powershell.exe', ['-NoProfile', '-File', resolve(consumer, 'icelines-browser/e2e/sample-browser-memory.ps1'), '-RootProcessId', String(report.root_process_id), '-StopFile', stopFile], { windowsHide: true, stdio: ['ignore', 'pipe', 'pipe'] });
  samplerFinished = new Promise(accept => { sampler.on('error', error => { samplerError += String(error); }); sampler.on('close', code => { samplerExit = code; accept(); }); });
  sampler.stderr.on('data', data => { samplerError += data; });
  createInterface({ input: sampler.stdout }).on('line', line => { try { samples.push({ phase, ...JSON.parse(line) }); } catch (error) { samplerError += String(error); } });
  browserSession = await browser.newBrowserCDPSession();
  browserSession.on('Tracing.dataCollected', value => events.push(...value.value));
  browserSession.on('Tracing.bufferUsage', value => { traceUsage = Math.max(traceUsage, value.percentFull ?? 0); });
  traceComplete = new Promise(accept => browserSession.once('Tracing.tracingComplete', accept));
  for (const name of ['targetCreated', 'targetInfoChanged', 'targetDestroyed']) browserSession.on(`Target.${name}`, value => targets.push({ phase, at: new Date().toISOString(), event: name, ...value }));
  await browserSession.send('Target.setDiscoverTargets', { discover: true });
  await browserSession.send('Tracing.start', { categories: '-*,__metadata,devtools.timeline,disabled-by-default-devtools.timeline' + (allocatorDumps ? ',disabled-by-default-memory-infra' : ''), transferMode: 'ReportEvents', bufferUsageReportingInterval: 1000 });
  tracing = true;
  const context = await browser.newContext({ serviceWorkers: 'allow', viewport: { width: 1280, height: 800 } });
  const page = await context.newPage(); pageSession = await context.newCDPSession(page);
  pageSession.on('ServiceWorker.workerVersionUpdated', value => versions.push({ phase, at: new Date().toISOString(), ...value }));
  await pageSession.send('ServiceWorker.enable');
  report.gpu_info = await browserSession.send('SystemInfo.getInfo');
  const engineUrl = new URL('src/worker.js', `http://127.0.0.1:${server.address().port}/ICELINES/workbench/`).href;
  const snapshot = async (name, action = async () => {}) => {
    phase = name;
    await browserSession.send('Tracing.recordClockSyncMarker', { syncId: name });
    await action();
    await expect.poll(() => samples.filter(sample => sample.phase === name).length, { timeout: 20000 }).toBeGreaterThanOrEqual(8);
    if (samplerExit !== undefined) throw new Error(`Sampler ended: ${samplerError}`);
    const before = samples.length - 1, started_at = new Date().toISOString();
    const process_types = (await browserSession.send('SystemInfo.getProcessInfo')).processInfo;
    const target_infos = (await browserSession.send('Target.getTargets')).targetInfos;
    const state = await page.evaluate(() => ({ url: location.href, offline: document.getElementById('offline-state')?.textContent,
      context: document.getElementById('context')?.textContent, result_count: document.getElementById('rows')?.getAttribute('data-result-count'), document_height: document.documentElement.scrollHeight, scroll_y: scrollY, dom_nodes: document.getElementsByTagName('*').length, controller: navigator.serviceWorker?.controller?.scriptURL ?? null }));
    const snapshot = { phase, started_at, sample_before_index: before,
      process_types, target_infos, engine_workers: target_infos.filter(target => target.type === 'worker' && target.url === engineUrl), state,
      frame_tree: await pageSession.send('Page.getFrameTree'), main_heap: await pageSession.send('Runtime.getHeapUsage'), main_dom: await pageSession.send('Memory.getDOMCounters') };
    snapshot.ended_at = new Date().toISOString(); snapshot.sample_after_index = samples.length - 1;
    report.snapshots.push(snapshot);
    if (allocatorDumps && ((fullWorkload && name !== 'diagnostic_catalog_ready') || ['diagnostic_blank', 'diagnostic_offline_ready', 'diagnostic_idle_40s', 'diagnostic_loaded_one', 'diagnostic_engine_restarted'].includes(name))) {
      snapshot.dump_request = { deterministic: false, levelOfDetail: 'detailed' };
      snapshot.dump_started_at = new Date().toISOString();
      snapshot.dump_response = await browserSession.send('Tracing.requestMemoryDump', snapshot.dump_request);
      snapshot.dump_finished_at = new Date().toISOString();
      if (!snapshot.dump_response.success) {
        if (!retainFailedDumps) throw new Error(`Memory dump failed: ${name}`);
        console.log(`Unavailable allocator dump: ${name}`);
      }
    }
    console.log(`Captured ${name}`);
  };
  await snapshot('diagnostic_blank');
  await snapshot('diagnostic_catalog_ready', async () => { await page.goto(`http://127.0.0.1:${server.address().port}/ICELINES/workbench/`); await expect(page.locator('#catalog option').first()).toBeAttached(); });
  await snapshot('diagnostic_offline_ready', async () => { await expect(page.locator('#offline-state')).toContainText('Application shell available offline', { timeout: 60000 }); });
  if (fullWorkload) {
    const { runFullWorkload } = await import('./full-workload.mjs');
    await runFullWorkload({ page, expect, root, archive: resolve(option('--archive')), report, samples, snapshot, setPhase: name => { phase = name; }, samplerAlive: () => { if (samplerExit !== undefined) throw new Error(`Sampler ended: ${samplerError}`); } });
  } else {
    await snapshot('diagnostic_idle_15s', () => pause(15000));
    await snapshot('diagnostic_idle_40s', () => pause(25000));
    if (report.snapshots.some(item => item.engine_workers.length)) throw new Error('Unexpected engine worker before first data load.');
    const catalog = JSON.parse(await readFile(resolve(root, 'catalog.json'), 'utf8'));
    const entry = catalog.packages.find(item => item.season_type === 'regular' && item.skaters > 0);
    await snapshot('diagnostic_loaded_one', async () => {
      if (!await page.locator('#load').isVisible()) await page.locator('#data-library > summary').click();
      await page.locator('#catalog').selectOption(entry.id); await page.locator('#load').click();
      await expect(page.locator('#rows')).toHaveAttribute('data-result-count', String(entry.skaters), { timeout: 60000 });
      await expect(page.locator('#rows')).toHaveJSProperty('inert', false);
      const first = page.locator('#rows tr[data-result-index] button').first(), name = await first.textContent();
      await first.click(); await expect(page.locator('#player-name')).toHaveText(name); await page.locator('#close-player').click();
      report.loaded = { id: entry.id, rows: entry.skaters, detail: name };
    });
    if (report.snapshots.at(-1).engine_workers.length !== 1) throw new Error('Missing unique loaded engine worker.');
    await snapshot('diagnostic_engine_restarted', async () => {
      if (!await page.locator('#restart-engine').isVisible()) await page.locator('#data-library > summary').click();
      await page.locator('#restart-engine').click(); await expect(page.locator('#status')).toContainText('Session-only data needs reloading', { timeout: 60000 }); await expect(page.locator('#rows tr')).toHaveCount(0);
    });
  }
  report.completed = true;
} catch (error) { failure = error; report.error = String(error); }
finally {
  phase = 'cleanup';
  if (tracing) {
    let timer;
    try { await browserSession.send('Tracing.end'); report.trace_complete = await Promise.race([traceComplete, new Promise((_, reject) => { timer = setTimeout(() => reject(new Error('Trace completion timeout')), 20000); })]); }
    catch (error) { report.trace_error = String(error); failure ??= error; report.completed = false; }
    finally { clearTimeout(timer); }
  }
  if (sampler && samplerExit === undefined) { await writeFile(stopFile, 'stop'); await samplerFinished; }
  if (samplerError || (sampler && samplerExit !== 0)) { report.sampler_error = samplerError || `exit${samplerExit}`; report.completed = false; failure ??= new Error(report.sampler_error); }
  await browser?.close(); await browserServer?.close(); if (server?.listening) await new Promise(accept => server.close(accept));
  report.trace_events = events.length; report.max_trace_buffer_usage = traceUsage; report.finished_at = new Date().toISOString();
  await writeFile(resolve(output, 'report.json'), JSON.stringify(report, null, 2) + '\n');
  await writeFile(resolve(output, 'samples.json'), JSON.stringify(samples) + '\n');
  await writeFile(resolve(output, 'trace.json'), JSON.stringify({ traceEvents: events }) + '\n');
  await writeFile(resolve(output, 'targets.json'), JSON.stringify(targets, null, 2) + '\n');
  await writeFile(resolve(output, 'service-worker-versions.json'), JSON.stringify(versions, null, 2) + '\n');
  console.log(`Startup diagnostic: ${output}; completed=${report.completed}`);
}
if (failure) throw failure;
