//! Memory tuning for the C allocator.
//!
//! glibc keeps one heap per thread and only returns freed memory to the OS
//! when the top of a heap is free. On small machines that makes a long
//! session look much bigger than it needs to be, so we cap the heaps, send
//! large buffers (file contents, text layouts) straight to `mmap` so they are
//! returned when freed, and trim periodically while the app is idle.

use std::cell::Cell;
use std::time::{Duration, Instant};

/// Requests above this size are served by `mmap` and returned on free.
const MMAP_THRESHOLD: libc::c_int = 128 * 1024;
/// How often idle memory is handed back to the OS.
const TRIM_INTERVAL: Duration = Duration::from_secs(30);

/// Applies the allocator settings. Call once, first thing in `main`.
pub fn tune_allocator() {
    // SAFETY: mallopt only changes allocator tunables and is called before
    // any other thread exists.
    unsafe {
        libc::mallopt(libc::M_ARENA_MAX, 2);
        libc::mallopt(libc::M_MMAP_THRESHOLD, MMAP_THRESHOLD);
        libc::mallopt(libc::M_TRIM_THRESHOLD, MMAP_THRESHOLD);
    }
}

/// Returns unused heap pages to the operating system.
pub fn release_unused() {
    // SAFETY: malloc_trim is always safe to call.
    unsafe {
        libc::malloc_trim(0);
    }
}

thread_local! {
    static LAST_TRIM: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// Trims at most once per [`TRIM_INTERVAL`]; cheap enough for every frame.
pub fn trim_periodically() {
    let now = Instant::now();
    let due = LAST_TRIM.with(|last| match last.get() {
        Some(t) if now.duration_since(t) < TRIM_INTERVAL => false,
        _ => {
            last.set(Some(now));
            true
        }
    });
    if due {
        release_unused();
    }
}
