//! The heap a request takes: an allocator that wraps another, counts its calls and their bytes, and keeps the bytes
//! live and the most that were live since a measurement started.

use std::alloc::{GlobalAlloc, Layout};
use std::sync::atomic::{AtomicUsize, Ordering};

pub struct Counting<A> {
    inner: A,
    live: AtomicUsize,
    peak: AtomicUsize,
    calls: AtomicUsize,
    bytes: AtomicUsize,
}

/// The counters when a measurement started.
pub struct Start {
    live: usize,
    calls: usize,
    bytes: usize,
}

/// What was allocated since a measurement started.
pub struct Taken {
    /// The most bytes that were live, above those live at the start.
    pub peak: usize,
    /// The allocations, and the bytes that they asked for, whether they were freed or not.
    pub calls: usize,
    pub bytes: usize,
}

impl<A> Counting<A> {
    pub const fn new(inner: A) -> Self {
        Self {
            inner,
            live: AtomicUsize::new(0),
            peak: AtomicUsize::new(0),
            calls: AtomicUsize::new(0),
            bytes: AtomicUsize::new(0),
        }
    }

    /// Starts a measurement: the peak starts again from the bytes live at this moment.
    pub fn start(&self) -> Start {
        let live = self.live.load(Ordering::Relaxed);
        self.peak.store(live, Ordering::Relaxed);
        Start {
            live,
            calls: self.calls.load(Ordering::Relaxed),
            bytes: self.bytes.load(Ordering::Relaxed),
        }
    }

    pub fn since(&self, start: &Start) -> Taken {
        Taken {
            peak: self.peak.load(Ordering::Relaxed).saturating_sub(start.live),
            calls: self.calls.load(Ordering::Relaxed) - start.calls,
            bytes: self.bytes.load(Ordering::Relaxed) - start.bytes,
        }
    }

    fn called(&self, bytes: usize) {
        self.calls.fetch_add(1, Ordering::Relaxed);
        self.bytes.fetch_add(bytes, Ordering::Relaxed);
    }

    fn grow(&self, bytes: usize) {
        let live = self.live.fetch_add(bytes, Ordering::Relaxed) + bytes;
        self.peak.fetch_max(live, Ordering::Relaxed);
    }

    fn shrink(&self, bytes: usize) {
        self.live.fetch_sub(bytes, Ordering::Relaxed);
    }
}

// SAFETY: every call goes to `inner`, which upholds `GlobalAlloc`'s contract; the counters only read the sizes.
unsafe impl<A: GlobalAlloc> GlobalAlloc for Counting<A> {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the caller's layout goes to `inner` unchanged.
        let pointer = unsafe { self.inner.alloc(layout) };
        if !pointer.is_null() {
            self.called(layout.size());
            self.grow(layout.size());
        }
        pointer
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: as `alloc`.
        let pointer = unsafe { self.inner.alloc_zeroed(layout) };
        if !pointer.is_null() {
            self.called(layout.size());
            self.grow(layout.size());
        }
        pointer
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        // SAFETY: `pointer` came from `inner` with `layout`, as the caller guarantees.
        unsafe { self.inner.dealloc(pointer, layout) };
        self.shrink(layout.size());
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: as `dealloc`, with the caller's new size.
        let moved = unsafe { self.inner.realloc(pointer, layout, new_size) };
        if !moved.is_null() {
            self.called(new_size);
            match new_size.checked_sub(layout.size()) {
                Some(grown) => self.grow(grown),
                None => self.shrink(layout.size() - new_size),
            }
        }
        moved
    }
}
