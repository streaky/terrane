pub trait Decode<'value> { fn decode(value: &'value str) -> Self; }
impl Decode<'_> for String {
    fn decode(value: &str) -> Self { value.to_owned() }
}
pub fn renamed_bound_value<T>() -> T
where for<'value> T: Decode<'value>,
{
    T::decode("renamed bound")
}
