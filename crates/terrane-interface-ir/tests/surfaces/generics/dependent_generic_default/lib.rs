pub struct Pair<T = String, U = T>(T, U);
pub fn default_pair() -> Pair { Pair(String::from("first"), String::from("second")) }
pub fn pair_text(value: Pair) -> String { value.0 + "/" + &value.1 }
