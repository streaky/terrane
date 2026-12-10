#[macro_export]
macro_rules! twice { ($value:expr) => { ($value) + ($value) }; }
