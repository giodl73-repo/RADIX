// EXP034: separate natural-idle observations, never a replacement normal peak.
import { spawn } from 'node:child_process';
import { createInterface } from 'node:readline';
import { writeFile } from 'node:fs/promises';
import { resolve } from 'node:path';

export async function collectIdleTail(rootProcess, samplerPath, output, normalCount) {
  const stop = resolve(output, 'idle-tail-stop');
  const samples = [];
  const report = { experiment: 'MISER-EXP-034', diagnostic: true, acceptance_eligible: false,
    root_process_id: rootProcess.pid, root_alive_before: rootProcess.exitCode === null,
    normal_sample_count: normalCount, requested_duration_ms: 40000, completed: false,
    started_monotonic_ns: process.hrtime.bigint().toString(), started_utc_ms: Date.now() };
  let sampler, exited, exitCode, errors = '';
  try {
    if (!report.root_alive_before) throw Error('Original browser root exited');
    sampler = spawn('powershell.exe', ['-NoProfile', '-File', samplerPath,
      '-RootProcessId', String(rootProcess.pid), '-StopFile', stop],
      { windowsHide: true, stdio: ['ignore', 'pipe', 'pipe'] });
    exited = new Promise(accept => {
      sampler.on('error', error => { errors += String(error); });
      sampler.on('close', code => { exitCode = code; accept(); });
    });
    sampler.stderr.on('data', data => { errors += data; });
    createInterface({ input: sampler.stdout }).on('line', line => {
      try { samples.push(JSON.parse(line)); } catch (error) { errors += String(error); }
    });
    const deadline = performance.now() + 45000;
    while ((samples.at(-1)?.elapsed_ms ?? 0) < 40000) {
      if (exitCode !== undefined || errors) throw Error(`Tail sampler failed: ${errors}`);
      if (performance.now() > deadline) throw Error('Tail did not cover40s within45s');
      await new Promise(accept => setTimeout(accept, 200));
    }
    report.root_alive_after = rootProcess.exitCode === null;
    if (!report.root_alive_after) throw Error('Original browser root exited during idle');
    report.completed = true;
  } catch (error) { report.error = String(error); }
  finally {
    if (sampler && exitCode === undefined) { await writeFile(stop, 'stop'); await exited; }
    report.sampler_exit_code = exitCode;
    report.stderr = errors;
    report.finished_monotonic_ns = process.hrtime.bigint().toString();
    report.finished_utc_ms = Date.now();
    report.sample_count = samples.length;
    await writeFile(resolve(output, 'idle-tail-samples.json'), JSON.stringify(samples) + '\n');
    await writeFile(resolve(output, 'idle-tail-report.json'), JSON.stringify(report, null, 2) + '\n');
  }
  if (!report.completed || exitCode !== 0 || errors) throw Error('Retained failed idle tail');
  return report;
}
