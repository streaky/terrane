/// A native failure, not a missing entry.
pub struct Fault {
    _private: (),
}

/// A pending lookup.
pub struct Lookup {
    cached: Option<u64>,
}

impl Lookup {
    /// Completes the lookup, consuming the request.
    pub async fn finish(self) -> Result<Option<u64>, Fault> {
        Ok(self.cached)
    }

    /// Tests the cache without consuming the request.
    pub fn ready(&self) -> bool {
        self.cached.is_some()
    }
}

/// Selects an associated value type.
pub trait Record {
    type Value;
}

/// Keeps the output tied to the input's record type.
pub fn selected<R: Record>(input: R) -> Option<R::Value> {
    let _ = input;
    None
}
