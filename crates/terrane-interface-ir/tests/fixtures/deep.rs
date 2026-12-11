pub struct Layer<T>(T);

// Rustdoc encodes each argument in several nested JSON containers. Thirty-two
// layers exceed the default JSON decoder depth despite being valid Rust.
pub type Deep = Layer<Layer<Layer<Layer<Layer<Layer<Layer<Layer<Layer<Layer<Layer<Layer<Layer<Layer<Layer<Layer<Layer<Layer<Layer<Layer<Layer<Layer<Layer<Layer<Layer<Layer<Layer<Layer<Layer<Layer<Layer<Layer<u8>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>>;

pub struct CopyProbe(i64);
impl CopyProbe {
    pub fn value(&self) -> i64 { self.0 }
}
