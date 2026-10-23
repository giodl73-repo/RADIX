// EXP036: only the late browser-CDP/trace/dump bundle differs between A and B.
import { writeFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { collectIdleTail } from './idle-tail.mjs';

const clock = () => process.hrtime.bigint().toString();
export async function observeIdle(browser, root, samplerPath, output, count, condition) {
  if (!['A', 'B'].includes(condition)) throw Error('Unknown observer condition');
  const report = { experiment: 'MISER-EXP-036', diagnostic: true, acceptance_eligible: false,
    condition, completed: false, started_monotonic_ns: clock(), requests: [], events: 0 };
  const events = [];
  let session, tracing = false, traceComplete, tail, bytes = 0, overflow = false;
  const timed = async promise => {
    let timer;
    try { return await Promise.race([promise, new Promise((_, reject) => { timer = setTimeout(() => reject(Error('Observer command timeout')), 20000); })]); }
    finally { clearTimeout(timer); }
  };
  const marker = async syncId => timed(session.send('Tracing.recordClockSyncMarker', { syncId }));
  const dump = async phase => {
    const request = { phase, deterministic: false, levelOfDetail: 'detailed', started_monotonic_ns: clock() };
    report.requests.push(request);
    request.response = await timed(session.send('Tracing.requestMemoryDump', { deterministic: false, levelOfDetail: 'detailed' }));
    request.finished_monotonic_ns = clock();
    if (!request.response.success) throw Error('Retain unavailable observer dump');
  };
  try {
    if (condition === 'B') {
      session = await browser.newBrowserCDPSession();
      session.on('Tracing.dataCollected', value => {
        for (const event of value.value) {
          bytes += Buffer.byteLength(JSON.stringify(event)) + 1;
          if (bytes > 64 * 1048576) overflow = true;
          else events.push(event);
        }
      });
      traceComplete = new Promise(accept => session.once('Tracing.tracingComplete', accept));
      await timed(session.send('Tracing.start', { categories: '-*,__metadata,devtools.timeline,disabled-by-default-devtools.timeline,disabled-by-default-memory-infra', transferMode: 'ReportEvents' }));
      tracing = true;
      await marker('observer_before_dump');
      await dump('before');
      await marker('observer_idle_start');
    }
    tail = await collectIdleTail(root, samplerPath, output, count);
    if (condition === 'B') {
      await marker('observer_idle_end');
      await dump('after');
      await marker('observer_after_dump');
    }
    report.completed = true;
  } catch (error) { report.error = String(error); }
  finally {
    if (tracing) {
      try {
        await timed(session.send('Tracing.end'));
        report.trace_complete = await timed(traceComplete);
      } catch (error) { report.trace_error = String(error); }
    }
    if (session) await session.detach().catch(error => { report.detach_error = String(error); });
    report.finished_monotonic_ns = clock();
    report.events = events.length;
    report.trace_overflow = overflow;
    if (condition === 'B') await writeFile(resolve(output, 'observer-trace.json'), JSON.stringify({ traceEvents: events }) + '\n');
    await writeFile(resolve(output, 'observer-report.json'), JSON.stringify(report, null, 2) + '\n');
  }
  if (!report.completed || report.trace_error || report.detach_error || overflow || (condition === 'B' && report.trace_complete?.dataLossOccurred !== false)) throw Error('Retained failed observer comparison');
  return { tail, observer: report };
}
