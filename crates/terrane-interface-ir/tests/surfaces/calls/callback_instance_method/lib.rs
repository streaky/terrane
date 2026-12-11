pub struct Registrar;

impl Registrar {
    pub fn apply<F: Fn(i64) -> i64 + Send + Sync + 'static>(&self, value: i64, callback: F) -> i64 {
        callback(value)
    }
}
