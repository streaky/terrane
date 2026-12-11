use std::collections::BTreeSet;
pub fn flags() -> BTreeSet<bool> { BTreeSet::from([true, false]) }
pub fn flag_code(value: BTreeSet<bool>) -> u8 {
    u8::from(value.contains(&true)) * 2 + u8::from(value.contains(&false))
}
