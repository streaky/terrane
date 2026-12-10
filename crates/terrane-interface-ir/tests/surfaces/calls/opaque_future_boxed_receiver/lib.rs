use std::future::Future;

pub struct Counter(i64);

impl Counter {
    pub fn finish(self: Box<Self>) -> impl Future<Output = i64> + Send {
        async move { self.0 }
    }
}
