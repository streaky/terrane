#[macro_export]
macro_rules! selected {
    ($condition:expr, $yes:expr, $no:expr) => { if $condition { $yes } else { $no } };
}
