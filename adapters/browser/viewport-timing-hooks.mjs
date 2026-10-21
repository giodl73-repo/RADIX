// Diagnostic wrapper only; the retained application bytes stay unchanged.
export async function installViewportTiming() {
  const { ViewportTable } = await import(new URL('src/viewport-table.js', location.href).href);
  const originalDraw = ViewportTable.prototype.draw;
  const originalRect = Element.prototype.getBoundingClientRect;
  const state = { phase: 'startup', draws: [], current: null, next: 0, overflow: false };
  globalThis.__miserViewportTiming = state;
  Element.prototype.getBoundingClientRect = function (...args) {
    const active = state.current;
    const start = performance.now();
    const result = Reflect.apply(originalRect, this, args);
    if (active) active.reads.push({ tag: this.tagName, id: this.id, start, end: performance.now() });
    return result;
  };
  ViewportTable.prototype.draw = function (...args) {
    if (state.draws.length >= 5000) { state.overflow = true; return Reflect.apply(originalDraw, this, args); }
    const previous = state.current;
    const record = { id: ++state.next, phase: state.phase, parent: previous?.id ?? null,
      forced_start: args[0] ?? null, mode: this.mode.value, rows: this.rows.length,
      start: performance.now(), reads: [], error: null };
    performance.mark(`miser_viewport_draw_${record.id}_begin`);
    state.current = record;
    try { return Reflect.apply(originalDraw, this, args); }
    catch (error) { record.error = String(error); throw error; }
    finally {
      state.current = previous;
      performance.mark(`miser_viewport_draw_${record.id}_end`);
      record.end = performance.now(); record.range = [this.start, this.end];
      state.draws.push(record);
    }
  };
}
