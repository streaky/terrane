pub struct Extensions { _value: i64 }
pub struct Request { extensions: Extensions }

impl Request {
    pub fn extensions(&self) -> &Extensions {
        &self.extensions
    }
}
