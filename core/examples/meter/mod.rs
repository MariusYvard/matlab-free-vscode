use std::{
    alloc::{GlobalAlloc, Layout, System},
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
    time::Instant,
};

struct Meter;
#[global_allocator]
static ALLOCATOR: Meter = Meter;
static CALLS: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);

fn record(size: usize) {
    CALLS.fetch_add(1, Relaxed);
    BYTES.fetch_add(size, Relaxed);
}

// SAFETY: this example only counts requests. All operations forward the
// original pointer, size and alignment unchanged to the same System allocator.
// The counters allocate no memory, including during runtime startup.
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        record(layout.size());
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        record(layout.size());
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        record(size);
        unsafe { System.realloc(ptr, layout, size) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

pub(super) fn timed(f: impl FnOnce()) -> (u128, usize, usize) {
    let calls = CALLS.load(Relaxed);
    let bytes = BYTES.load(Relaxed);
    let start = Instant::now();
    f();
    (
        start.elapsed().as_nanos(),
        CALLS.load(Relaxed).wrapping_sub(calls),
        BYTES.load(Relaxed).wrapping_sub(bytes),
    )
}
