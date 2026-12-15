#[derive(Default)]
pub struct ReserveCounter {
    invocations: usize,
}

impl ReserveCounter {
    pub fn invocations(&self) -> usize {
        self.invocations
    }

    pub fn reserve(&mut self, _additional: usize) {
        // Even a zero-capacity request must register entry into the native method.
        self.invocations += 1;
    }

    pub fn record(&mut self, high: u8, low: u16, enabled: bool) {
        if enabled {
            self.invocations = usize::from(high) * 100 + usize::from(low);
        }
    }
}
