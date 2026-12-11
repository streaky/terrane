#![recursion_limit = "512"]

macro_rules! lists {
    ($inner:ty;) => { $inner };
    ($inner:ty; _ $($tail:tt)*) => { Vec<lists!($inner; $($tail)*)> };
}

// Twelve rows of ten layers and three more: the artifact's root, namespaces,
// namespace, declarations, and declaration mappings bring this to 128.
macro_rules! at_limit {
    ($inner:ty) => {
        lists!($inner;
            _ _ _ _ _ _ _ _ _ _
            _ _ _ _ _ _ _ _ _ _
            _ _ _ _ _ _ _ _ _ _
            _ _ _ _ _ _ _ _ _ _
            _ _ _ _ _ _ _ _ _ _
            _ _ _ _ _ _ _ _ _ _
            _ _ _ _ _ _ _ _ _ _
            _ _ _ _ _ _ _ _ _ _
            _ _ _ _ _ _ _ _ _ _
            _ _ _ _ _ _ _ _ _ _
            _ _ _ _ _ _ _ _ _ _
            _ _ _ _ _ _ _ _ _ _
            _ _ _
        )
    };
}

pub fn at_limit() -> at_limit!(bool) { Vec::new() }
pub fn beyond_limit() -> at_limit!(Vec<bool>) { Vec::new() }
pub fn sibling() -> bool { true }
