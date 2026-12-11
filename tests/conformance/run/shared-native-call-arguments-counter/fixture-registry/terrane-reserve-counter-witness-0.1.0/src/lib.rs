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
}
