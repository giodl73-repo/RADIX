// Explicitly diagnostic instrumentation. Never install in normal acceptance runs.
export function installQueryTiming() {
  const state = { active: null, errors: [] };
  globalThis.__miserQueryTiming = state;
  const NativeWorker = globalThis.Worker;
  globalThis.Worker = new Proxy(NativeWorker, {
    construct(target, args) {
      const worker = new target(...args);
      const post = worker.postMessage;
      worker.postMessage = function (...args) {
        const request = args[0];
        const active = state.active;
        if (active && request?.operation === 'query') {
          active.requests.push({ id: request.request_id, at: performance.now() });
        }
        return Reflect.apply(post, this, args);
      };
      // Register before EngineClient's onmessage handler. This observes receipt,
      // including worker queue/execution/serialization/transport, not Rust alone.
      worker.addEventListener('message', event => {
        const active = state.active;
        if (active?.requests.some(r => r.id === event.data?.request_id)) {
          active.replies.push({ id: event.data.request_id, at: performance.now(),
            rows: event.data.value?.rows?.length ?? null, error: !!event.data.error });
        }
      });
      return worker;
    },
  });
  document.addEventListener('submit', event => {
    if (event.target.id === 'query' && state.active) state.active.submits.push(performance.now());
  }, true);
  document.addEventListener('DOMContentLoaded', () => {
    const rows = document.querySelector('#rows');
    if (!rows) { state.errors.push('missing rows'); return; }
    new MutationObserver(() => {
      const active = state.active;
      if (active && active.replies.length && active.commit === null && !rows.inert
          && Number(rows.dataset.resultCount) === active.expected_rows
          && document.querySelector('#query-summary').textContent.includes(`${active.expected_rows} skaters`)) {
        active.commit = performance.now();
      }
    }).observe(rows, { attributes: true, childList: true, subtree: true });
  });
}
