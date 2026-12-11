pub struct Opaque<T = String>(T);
impl<T> Opaque<T> { pub fn into_value(self) -> T { self.0 } }
pub fn make_text() -> Opaque<String> { Opaque(String::from("text")) }
pub fn make_flag() -> Opaque<bool> { Opaque(true) }
