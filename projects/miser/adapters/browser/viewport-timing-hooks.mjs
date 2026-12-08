// Diagnostic wrapper only; the retained application bytes stay unchanged.
export async function installViewportTiming(options = {}) {
  const { ViewportTable } = await import(new URL('src/viewport-table.js', location.href).href);
  const originalDraw = ViewportTable.prototype.draw;
  const originalRect = Element.prototype.getBoundingClientRect;
  const state = { phase: 'startup', draws: [], current: null, next: 0, overflow: false };
  if (options.render) { state.renders = []; state.renderCurrent = null; state.nextRender = 0; }
  globalThis.__miserViewportTiming = state;
  Element.prototype.getBoundingClientRect = function (...args) {
    const active = state.current ?? state.renderCurrent;
    const start = performance.now();
    const result = Reflect.apply(originalRect, this, args);
    if (active) active.reads.push({ tag: this.tagName, id: this.id, start, end: performance.now() });
    return result;
  };
  ViewportTable.prototype.draw = function (...args) {
    if (state.draws.length >= 5000) { state.overflow = true; return Reflect.apply(originalDraw, this, args); }
    const previous = state.current;
    const record = { id: ++state.next, phase: state.phase, parent: previous?.id ?? null,
      render_id: state.renderCurrent?.id ?? null,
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
  if (options.render) {
    const originalRender = ViewportTable.prototype.render;
    ViewportTable.prototype.render = function (...args) {
      if (state.renders.length >= 5000) { state.overflow = true; return Reflect.apply(originalRender, this, args); }
      const previous = state.renderCurrent;
      const record = { id: ++state.nextRender, phase: state.phase, parent: previous?.id ?? null,
        mode: this.mode.value, rows: args[0].length, start: performance.now(), reads: [], error: null };
      performance.mark(`miser_viewport_render_${record.id}_begin`);
      state.renderCurrent = record;
      try { return Reflect.apply(originalRender, this, args); }
      catch (error) { record.error = String(error); throw error; }
      finally {
        state.renderCurrent = previous;
        performance.mark(`miser_viewport_render_${record.id}_end`);
        record.end = performance.now(); record.range = [this.start, this.end];
        state.renders.push(record);
      }
    };
  }
}
