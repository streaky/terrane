#[macro_export]
macro_rules! choose {
    ($condition:expr, $yes:expr, $no:expr) => {
        if $condition { $yes } else { $no }
    };
}

pub mod layout {
    pub use crate::choose as combine;
}
