use std::sync::atomic::{AtomicUsize, Ordering};

static COPY_PROBE_CLONES: AtomicUsize = AtomicUsize::new(0);

#[derive(Copy)]
pub struct CopyProbe(i64);

impl Clone for CopyProbe {
    fn clone(&self) -> Self {
        COPY_PROBE_CLONES.fetch_add(1, Ordering::SeqCst);
        *self
    }
}

impl CopyProbe {
    pub fn new(value: i64) -> Self { Self(value) }
    pub fn value(&self) -> i64 { self.0 }
    pub fn reset_clones() { COPY_PROBE_CLONES.store(0, Ordering::SeqCst); }
    pub fn clones() -> usize { COPY_PROBE_CLONES.load(Ordering::SeqCst) }
}
