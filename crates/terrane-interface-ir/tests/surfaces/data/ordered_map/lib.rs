use std::collections::BTreeMap;
pub fn lookup() -> BTreeMap<String, bool> { BTreeMap::from([(String::from("present"), true)]) }
pub fn mapping_value(value: BTreeMap<String, bool>) -> bool { value["present"] }
