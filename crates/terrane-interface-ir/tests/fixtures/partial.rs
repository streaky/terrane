/// This operation is representable without its sibling.
pub fn available() -> u32 { 7 }

/// The interface IR does not expose raw pointer parameters.
pub fn pointer_address(value: *const u32) -> bool { value.is_null() }

pub type Rows = Vec<Vec<i64>>;

pub fn rows(values: Rows) -> Rows { values }
