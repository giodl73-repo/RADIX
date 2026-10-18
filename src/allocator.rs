//! Binary-only requested-byte instrumentation, not an RSS or allocator-overhead profiler.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

pub struct MeasuredSystem;
static LIVE: AtomicU64 = AtomicU64::new(0);
static PEAK: AtomicU64 = AtomicU64::new(0);
static CALLS: AtomicU64 = AtomicU64::new(0);
static REQUESTED: AtomicU64 = AtomicU64::new(0);

fn added(size: usize) {
    let live = LIVE.fetch_add(size as u64, Relaxed) + size as u64;
    PEAK.fetch_max(live, Relaxed);
    CALLS.fetch_add(1, Relaxed);
    REQUESTED.fetch_add(size as u64, Relaxed);
}

// SAFETY: Every operation forwards its original pointer/layout to System. Counters
// use only atomics and never allocate, panic, or alter allocation results. The
// measurement workload is single-threaded; unrelated threads would contaminate it.
unsafe impl GlobalAlloc for MeasuredSystem {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: Caller satisfies GlobalAlloc's layout requirements.
        let pointer = unsafe { System.alloc(layout) };
        if !pointer.is_null() {
            added(layout.size());
        }
        pointer
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: Same forwarding contract as alloc.
        let pointer = unsafe { System.alloc_zeroed(layout) };
        if !pointer.is_null() {
            added(layout.size());
        }
        pointer
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        // SAFETY: Caller supplies the live allocation and its matching layout.
        unsafe { System.dealloc(pointer, layout) };
        LIVE.fetch_sub(layout.size() as u64, Relaxed);
    }
    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        // SAFETY: Original allocation/layout and new size come from the caller.
        let result = unsafe { System.realloc(pointer, layout, size) };
        if !result.is_null() {
            LIVE.fetch_sub(layout.size() as u64, Relaxed);
            added(size);
        }
        result
    }
}

pub struct Scope {
    live: u64,
    calls: u64,
    requested: u64,
}

/// Read the current process-wide requested allocation count without allocating
/// or resetting the peak. Callers subtract a baseline captured after inputs and
/// observation buffers are prepared; this is not allocator overhead or RSS.
pub fn live_requested_bytes() -> u64 {
    LIVE.load(Relaxed)
}

impl Scope {
    pub fn start() -> Self {
        let live = live_requested_bytes();
        PEAK.store(live, Relaxed);
        Self {
            live,
            calls: CALLS.load(Relaxed),
            requested: REQUESTED.load(Relaxed),
        }
    }
    /// Capture before formatting, logging, or dropping the measured structure.
    pub fn finish(self) -> (u64, u64, u64, u64) {
        (
            LIVE.load(Relaxed) - self.live,
            PEAK.load(Relaxed) - self.live,
            CALLS.load(Relaxed) - self.calls,
            REQUESTED.load(Relaxed) - self.requested,
        )
    }
}
