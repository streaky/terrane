pub struct Error;
pub trait Deserialize<'de>: Sized {
    fn deserialize(value: &'de str) -> Result<Self, Error>;
}
impl Deserialize<'_> for i64 {
    fn deserialize(value: &str) -> Result<Self, Error> { value.parse().map_err(|_| Error) }
}
pub fn from_str<'a, T: Deserialize<'a>>(value: &'a str) -> Result<T, Error> {
    T::deserialize(value)
}
