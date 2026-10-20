// Diagnostic adapter: workload actions copied from the pinned consumer normal sampler.
import { readFile } from 'node:fs/promises';
import { basename, resolve } from 'node:path';
import { createHash } from 'node:crypto';
export async function runFullWorkload({ page, expect, root, archive, report, samples, snapshot, setPhase, samplerAlive }) {
  const pause = ms => new Promise(accept => setTimeout(accept, ms));
  const archiveBytes = await readFile(archive);
  const archiveSeason = basename(archive).match(/^data-(\d{8})\.tar\.gz$/)?.[1];
  if (!archiveSeason) throw new Error('Official archive filename required');
  report.archive = { sha256: createHash('sha256').update(archiveBytes).digest('hex'), bytes: archiveBytes.length };
  report.packages = []; report.imports = []; report.warm_query_ms = [];
  let viewportRenderer = false;
  const queryCommitted = async expectedRows => {
    if (viewportRenderer) {
      // Validate the complete result, not just the currently mounted slice.
      await expect(page.locator('#rows')).toHaveAttribute('data-result-count', String(expectedRows), { timeout: 60000 });
      await expect(page.locator('#query-summary')).toContainText(`${expectedRows} skaters`);
      // 800 CSS pixels / 72-pixel rows, rounded up, plus 16 overscan rows per side.
      expect(await page.locator('#rows tr[data-result-index]').count()).toBeLessThanOrEqual(44);
    } else await expect(page.locator('#rows tr')).toHaveCount(expectedRows, { timeout: 60000 });
    // Attached rows retain their count while a request is pending. The form
    // stays enabled too, so neither condition alone proves query completion.
    await expect(page.locator('#rows')).toHaveJSProperty('inert', false, { timeout: 60000 });
  };
  report.query_completion = 'Complete result count (and query summary for viewport rendering), then pending tbody.inert cleared before starting the next query.';
  viewportRenderer = await page.locator('#table-view').count() > 0;
  const catalog = JSON.parse(await readFile(resolve(root, 'catalog.json'), 'utf8'));
  if (catalog.packages.length !== 75) throw new Error('Expected pinned75-package corpus');
  for (const [index, entry] of catalog.packages.entries()) {
    samplerAlive();
    const phase = `package_${entry.id}`; setPhase(phase);
    if (!(await page.locator('#load').isVisible())) await page.locator('#data-library > summary').click();
    await page.locator('#catalog').selectOption(entry.id);
    const before = performance.now();
    await page.locator('#load').click();
    await expect(page.locator('#context')).toContainText(String(entry.season));
    await expect(page.locator('#context')).toContainText(entry.season_type);
    await expect(page.locator('#query-summary')).toContainText('skaters', { timeout: 60000 });
    await queryCommitted(entry.skaters);
    await expect(page.locator('#load')).toBeEnabled();
    const residents = await page.locator('#resident-library > li').count();
    expect(residents).toBeLessThanOrEqual(8);
    report.packages.push({ id: entry.id, bytes: entry.bytes, load_and_render_ms: performance.now() - before, rows: entry.skaters, resident_windows: residents });
    console.log(`Loaded ${index + 1}/${catalog.packages.length}: ${entry.id}, residents ${residents}`);
    await expect.poll(() => samples.filter(sample => sample.phase === phase).length, { timeout: 15000 }).toBeGreaterThanOrEqual(2);
    if ([8, 9, 75].includes(index + 1)) await snapshot(`diagnostic_after_${index + 1}`);
  }
  for (const seasonType of ['regular', 'playoff']) {
    setPhase(`archive_${seasonType}`);
    if (!(await page.locator('#import').isVisible())) await page.locator('#data-library > summary').click();
    await page.locator('#import-type').selectOption(seasonType);
    const before = performance.now();
    await page.locator('#import').setInputFiles(archive);
    await expect(page.locator('#context')).toContainText(archiveSeason, { timeout: 60000 });
    await expect(page.locator('#context')).toContainText(seasonType, { timeout: 60000 });
    const expectedPackage = catalog.packages.find(entry => String(entry.season) === archiveSeason && entry.season_type === seasonType);
    if (!expectedPackage) throw new Error('Archive context must exist in the verified artifact catalog.');
    await queryCommitted(expectedPackage.skaters);
    await expect(page.locator('#status')).toContainText('Imported into memory', { timeout: 60000 });
    await expect(page.locator('#rows tr').first()).toBeAttached();
    report.imports.push({ season_type: seasonType, import_and_render_ms: performance.now() - before, rows: viewportRenderer ? Number(await page.locator('#rows').getAttribute('data-result-count')) : await page.locator('#rows tr').count() });
    await pause(1000);
    await snapshot(`diagnostic_archive_${seasonType}`);
  }
  setPhase('warm_query');
  await page.locator('#filter').fill('p>=1 AND gp>=1');
  const expectedRows = viewportRenderer
    // The same fixture expectation as the full-table cell check, independent of
    // the mounted viewport. This does not truncate or alter the engine query.
    ? JSON.parse(await readFile(resolve(root, catalog.packages.find(entry => String(entry.season) === archiveSeason && entry.season_type === 'playoff').url), 'utf8')).stats.filter(row => row.gamesPlayed >= 1 && row.points >= 1).length
    : await page.locator('#rows tr').evaluateAll(rows => rows.filter(row => Number(row.cells[3].textContent) >= 1 && Number(row.cells[6].textContent) >= 1).length);
  if (!expectedRows) throw new Error('Imported playoff fixture needs nonempty warm-query results.');
  for (let index = 0; index < 20; index++) {
    const before = performance.now();
    await page.locator('#query button[type="submit"]').click();
    await queryCommitted(expectedRows);
    await expect(page.locator('#query button[type="submit"]')).toBeEnabled();
    report.warm_query_ms.push(performance.now() - before);
  }
  setPhase('resident_settled');
  await pause(1500);
  await snapshot('diagnostic_queries_settled');
  setPhase('engine_restarted');
  if (!(await page.locator('#restart-engine').isVisible())) await page.locator('#data-library > summary').click();
  await page.locator('#restart-engine').click();
  await expect(page.locator('#status')).toContainText('Session-only data needs reloading', { timeout: 60000 });
  await expect(page.locator('#rows tr')).toHaveCount(0);
  await pause(2000);
  await snapshot('diagnostic_engine_restarted');
  if (report.packages.length !== 75 || report.imports.length !== 2 || report.warm_query_ms.length !== 20) throw new Error('Incomplete full workload');
}
