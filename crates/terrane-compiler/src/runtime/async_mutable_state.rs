pub struct TerraneAsyncMutableState<Value> {
    value: std::sync::Arc<std::sync::Mutex<Value>>,
}

impl<Value> TerraneAsyncMutableState<Value> {
    fn new(value: Value) -> Self {
        Self {
            value: std::sync::Arc::new(std::sync::Mutex::new(value)),
        }
    }

    fn share(&self) -> Self {
        Self {
            value: self.value.clone(),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Value> {
        self.value
            .lock()
            .expect("mutable async callable state lock poisoned")
    }
}

impl<Value: Clone> TerraneAsyncMutableState<Value> {
    fn snapshot(&self) -> Value {
        self.lock().clone()
    }
}

impl<Value: Clone> Clone for TerraneAsyncMutableState<Value> {
    fn clone(&self) -> Self {
        Self::new(self.snapshot())
    }
}
